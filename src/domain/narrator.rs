use crate::domain::ubl::{UblEvent, EventType, ActorRole};
use serde_json::Value;
use std::collections::HashMap;

pub struct Narrator;

impl Narrator {
    /// Constrói uma narrativa contextual rica a partir dos eventos do UBL
    pub fn build_context_narrative(events: &[UblEvent], project_files: Option<&HashMap<String, String>>) -> String {
        let mut narrative = String::from("# Contexto do Projeto\n\n");

        // 1. Resumo Executivo
        narrative.push_str("## Resumo da Sessão\n");
        let recent_events: Vec<_> = events.iter().rev().take(10).collect();
        
        let mut user_messages = 0;
        let mut agent_actions = 0;
        let mut code_changes = 0;

        for event in &recent_events {
            match event.event_type {
                EventType::MessageSent => {
                    if matches!(event.role, ActorRole::User) {
                        user_messages += 1;
                    } else {
                        agent_actions += 1;
                    }
                }
                EventType::CodeChanged => code_changes += 1,
                _ => {}
            }
        }

        narrative.push_str(&format!(
            "- Interações do usuário: {}\n",
            user_messages
        ));
        narrative.push_str(&format!(
            "- Respostas do agente: {}\n",
            agent_actions
        ));
        narrative.push_str(&format!(
            "- Mudanças de código: {}\n\n",
            code_changes
        ));

        // 2. Timeline de Eventos Relevantes
        narrative.push_str("## Timeline de Eventos\n");
        for event in recent_events.iter().rev() {
            let role_str = match event.role {
                ActorRole::User => "👤 Usuário",
                ActorRole::Agent => "🤖 Ricardo",
                ActorRole::System => "⚙️ Sistema",
            };

            let event_desc = match event.event_type {
                EventType::MessageSent => {
                    event.payload["text"]
                        .as_str()
                        .unwrap_or("[mensagem]")
                        .chars()
                        .take(100)
                        .collect::<String>()
                }
                EventType::CodeChanged => {
                    format!(
                        "Modificou: {}",
                        event.payload["file_path"]
                            .as_str()
                            .unwrap_or("arquivo desconhecido")
                    )
                }
                EventType::CodeRead => {
                    format!(
                        "Leu: {}",
                        event.payload["file_path"]
                            .as_str()
                            .unwrap_or("arquivo desconhecido")
                    )
                }
                EventType::CmdExecuted => {
                    format!(
                        "Executou: {}",
                        event.payload["command"]
                            .as_str()
                            .unwrap_or("comando")
                    )
                }
                _ => format!("{:?}", event.event_type),
            };

            narrative.push_str(&format!(
                "- {}: {}\n",
                role_str, event_desc
            ));
        }
        narrative.push_str("\n");

        // 3. Estado Atual dos Arquivos (se disponível)
        if let Some(files) = project_files {
            narrative.push_str("## Arquivos Relevantes do Projeto\n");
            for (path, content) in files.iter().take(5) {
                let preview: String = content
                    .chars()
                    .take(200)
                    .collect();
                narrative.push_str(&format!(
                    "### {}\n```\n{}...\n```\n\n",
                    path, preview
                ));
            }
        }

        narrative
    }

    /// Extrai informações estruturadas dos eventos para o prompt
    pub fn extract_key_insights(events: &[UblEvent]) -> String {
        let mut insights = String::new();

        // Última intenção do usuário
        if let Some(last_user_msg) = events.iter().rev()
            .find(|e| matches!(e.role, ActorRole::User) && matches!(e.event_type, EventType::MessageSent)) {
            if let Some(text) = last_user_msg.payload.get("text").and_then(|v| v.as_str()) {
                insights.push_str(&format!("Última solicitação do usuário: {}\n", text));
            }
        }

        // Problemas recentes
        let errors: Vec<_> = events.iter()
            .rev()
            .take(20)
            .filter(|e| matches!(e.event_type, EventType::Error | EventType::CmdExecuted))
            .filter(|e| {
                e.payload.get("success")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true) == false
            })
            .collect();

        if !errors.is_empty() {
            insights.push_str("\n⚠️ Problemas recentes detectados:\n");
            for err in errors.iter().take(3) {
                if let Some(msg) = err.payload.get("error").and_then(|v| v.as_str()) {
                    insights.push_str(&format!("- {}\n", msg));
                }
            }
        }

        insights
    }
}

