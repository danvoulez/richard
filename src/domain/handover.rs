use crate::domain::ubl::{LedgerService, NewEventDto, EventType, ActorRole};
use crate::error::AppError;
use serde_json::json;
use uuid::Uuid;
use std::sync::Arc;

pub struct HandoverWriter;

impl HandoverWriter {
    /// Gera um resumo de handover para a próxima sessão
    pub async fn generate_handover(
        ledger: Arc<LedgerService>,
        project_id: &str,
        agent_id: Uuid,
        recent_events: &[crate::domain::ubl::UblEvent],
    ) -> Result<String, AppError> {
        let mut summary = String::from("# Handover - Resumo da Sessão\n\n");

        // 1. Estado Atual
        summary.push_str("## Estado Atual do Projeto\n");
        
        let code_changes: Vec<_> = recent_events
            .iter()
            .filter(|e| matches!(e.event_type, EventType::CodeChanged))
            .collect();

        if !code_changes.is_empty() {
            summary.push_str("### Arquivos Modificados:\n");
            for event in code_changes.iter().take(10) {
                if let Some(path) = event.payload.get("file_path").and_then(|v| v.as_str()) {
                    summary.push_str(&format!("- {}\n", path));
                }
            }
        }

        // 2. Problemas Conhecidos
        let errors: Vec<_> = recent_events
            .iter()
            .filter(|e| matches!(e.event_type, EventType::Error))
            .collect();

        if !errors.is_empty() {
            summary.push_str("\n### Problemas Identificados:\n");
            for err in errors.iter().take(5) {
                if let Some(msg) = err.payload.get("error").and_then(|v| v.as_str()) {
                    summary.push_str(&format!("- {}\n", msg));
                }
            }
        }

        // 3. Próximos Passos Sugeridos
        summary.push_str("\n## Próximos Passos\n");
        summary.push_str("- Revisar mudanças de código realizadas\n");
        summary.push_str("- Validar que o projeto compila sem erros\n");
        summary.push_str("- Continuar desenvolvimento conforme solicitado pelo usuário\n");

        // Registrar o handover no ledger
        ledger.record(NewEventDto {
            project_id: project_id.to_string(),
            actor_id: agent_id,
            role: ActorRole::Agent,
            event_type: EventType::Handover,
            payload: json!({
                "summary": summary.clone(),
                "events_count": recent_events.len(),
                "code_changes_count": code_changes.len(),
            }),
        }).await?;

        Ok(summary)
    }
}

