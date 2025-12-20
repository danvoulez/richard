use crate::error::AppError;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use blake3::Hasher;
use ed25519_dalek::{Signer, SigningKey};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize, sqlx::Type, Clone, PartialEq)]
#[sqlx(type_name = "event_type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EventType {
    MessageSent,
    CodeRead,
    CodeChanged,
    CmdExecuted,
    Handover,
    Error,
}

#[derive(Debug, Serialize, Deserialize, sqlx::Type, Clone, PartialEq)]
#[sqlx(type_name = "actor_role", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActorRole {
    User,
    Agent,
    System,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, Clone)]
pub struct UblEvent {
    pub sequence_id: i64,
    pub project_id: String,
    pub actor_id: Uuid,
    pub role: ActorRole,
    pub event_type: EventType,
    pub payload: Value,
    pub created_at: DateTime<Utc>,
    pub prev_hash: String,
    pub curr_hash: String,
    pub signature: String,
}

pub struct NewEventDto {
    pub project_id: String,
    pub actor_id: Uuid,
    pub role: ActorRole,
    pub event_type: EventType,
    pub payload: Value,
}

#[derive(Clone)]
pub struct LedgerService {
    pool: PgPool,
    signer: SigningKey,
}

impl LedgerService {
    pub fn new(pool: PgPool, private_key_hex: &str) -> Result<Self, AppError> {
        let bytes = hex::decode(private_key_hex)
            .map_err(|e| AppError::Crypto(format!("Invalid private key hex: {}", e)))?;
        
        let bytes_array: [u8; 32] = bytes.try_into()
            .map_err(|_| AppError::Crypto("Invalid private key length".into()))?;
            
        let signer = SigningKey::from_bytes(&bytes_array);

        Ok(Self { pool, signer })
    }

    pub async fn record(&self, event: NewEventDto) -> Result<UblEvent, AppError> {
        let mut tx = self.pool.begin().await?;

        let last_event_opt = sqlx::query!(
            r#"SELECT curr_hash FROM events 
               WHERE project_id = $1 
               ORDER BY sequence_id DESC LIMIT 1 FOR UPDATE"#,
            event.project_id
        )
        .fetch_optional(&mut *tx)
        .await?;

        let prev_hash = match last_event_opt {
            Some(row) => row.curr_hash,
            None => self.genesis_hash(&event.project_id),
        };

        let curr_hash = self.compute_hash(
            &prev_hash, 
            &event.actor_id, 
            &event.role, 
            &event.event_type, 
            &event.payload
        )?;

        let signature = self.sign_hash(&curr_hash);

        let rec = sqlx::query_as!(
            UblEvent,
            r#"
            INSERT INTO events 
            (project_id, actor_id, role, event_type, payload, prev_hash, curr_hash, signature)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING 
                sequence_id, project_id, actor_id, role as "role: ActorRole", 
                event_type as "event_type: EventType", payload, created_at, 
                prev_hash, curr_hash, signature
            "#,
            event.project_id,
            event.actor_id,
            event.role as ActorRole,
            event.event_type as EventType,
            event.payload,
            prev_hash,
            curr_hash,
            signature
        )
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(rec)
    }

    pub async fn fetch_context(&self, project_id: &str, limit: i64) -> Result<Vec<UblEvent>, AppError> {
        let events = sqlx::query_as!(
            UblEvent,
            r#"SELECT 
                sequence_id, project_id, actor_id, role as "role: ActorRole", 
                event_type as "event_type: EventType", payload, created_at, 
                prev_hash, curr_hash, signature
               FROM events 
               WHERE project_id = $1 
               ORDER BY sequence_id DESC LIMIT $2"#,
            project_id,
            limit
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(events.into_iter().rev().collect())
    }

    pub async fn get_last_handover(&self, project_id: &str) -> Result<Option<UblEvent>, AppError> {
        let event = sqlx::query_as!(
            UblEvent,
            r#"SELECT 
                sequence_id, project_id, actor_id, role as "role: ActorRole", 
                event_type as "event_type: EventType", payload, created_at, 
                prev_hash, curr_hash, signature
               FROM events 
               WHERE project_id = $1 AND event_type = 'HANDOVER'
               ORDER BY sequence_id DESC LIMIT 1"#,
            project_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(event)
    }

    fn genesis_hash(&self, project_id: &str) -> String {
        let mut hasher = Hasher::new();
        hasher.update(b"GENESIS_BLOCK_RICARDO_V1");
        hasher.update(project_id.as_bytes());
        hasher.finalize().to_hex().to_string()
    }

    fn compute_hash(
        &self, 
        prev_hash: &str, 
        actor: &Uuid, 
        role: &ActorRole, 
        evt_type: &EventType, 
        payload: &Value
    ) -> Result<String, AppError> {
        let mut hasher = Hasher::new();
        
        hasher.update(prev_hash.as_bytes());
        hasher.update(actor.as_bytes());
        
        let role_str = serde_json::to_string(role).map_err(|e| AppError::Logic(e.to_string()))?;
        hasher.update(role_str.as_bytes());

        let type_str = serde_json::to_string(evt_type).map_err(|e| AppError::Logic(e.to_string()))?;
        hasher.update(type_str.as_bytes());

        let payload_str = serde_json::to_string(payload).map_err(|e| AppError::Logic(e.to_string()))?;
        hasher.update(payload_str.as_bytes());

        Ok(hasher.finalize().to_hex().to_string())
    }

    fn sign_hash(&self, hash: &str) -> String {
        let signature = self.signer.sign(hash.as_bytes());
        hex::encode(signature.to_bytes())
    }
}

