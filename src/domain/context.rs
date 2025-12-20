use crate::domain::ubl::{UblEvent, EventType, ActorRole};
use crate::error::AppError;
use serde_json::Value;
use std::collections::HashMap;

/// Estratégia para construir o context window de forma eficiente
pub struct ContextBuilder {
    max_tokens: usize,
    reserved_tokens: usize, // Para system prompt, tools, etc
}

impl ContextBuilder {
    pub fn new(max_tokens: usize) -> Self {
        Self {
            max_tokens,
            reserved_tokens: 2000, // Reserva para system prompt, tools, etc
        }
    }

    /// Estima tokens de uma string (aproximação: 1 token ≈ 4 caracteres)
    fn estimate_tokens(&self, text: &str) -> usize {
        text.len() / 4
    }

    /// Constrói o context window otimizado a partir dos eventos
    pub fn build_context_window(
        &self,
        events: &[UblEvent],
        last_handover: Option<&UblEvent>,
    ) -> Result<ContextWindow, AppError> {
        let available_tokens = self.max_tokens - self.reserved_tokens;
        let mut used_tokens = 0;
        let mut selected_events = Vec::new();
        let mut conversation_history = Vec::new();

        // 1. Incluir handover se disponível (resumo de contexto antigo)
        if let Some(handover) = last_handover {
            let handover_text = handover.payload.get("summary")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let tokens = self.estimate_tokens(handover_text);
            if tokens < available_tokens / 4 {
                used_tokens += tokens;
                // Handover será incluído no contexto narrativo
            }
        }

        // 2. Priorizar eventos recentes e importantes
        // Estratégia: 
        // - Últimos 20 eventos sempre incluídos (conversa recente)
        // - Eventos importantes (CODE_CHANGED, ERROR) sempre incluídos
        // - Preencher resto com eventos mais antigos se couber

        let recent_events: Vec<_> = events.iter().rev().take(20).collect();
        let important_events: Vec<_> = events.iter()
            .filter(|e| matches!(e.event_type, EventType::CodeChanged | EventType::Error | EventType::Handover))
            .collect();

        // 3. Construir histórico de conversa (apenas MESSAGE_SENT)
        for event in events.iter().rev() {
            if matches!(event.event_type, EventType::MessageSent) {
                let role = match event.role {
                    ActorRole::User => "user",
                    ActorRole::Agent => "assistant",
                    _ => continue,
                };

                if let Some(text) = event.payload.get("text").and_then(|v| v.as_str()) {
                    let event_text = format!("{}: {}", role, text);
                    let tokens = self.estimate_tokens(&event_text);
                    
                    if used_tokens + tokens < available_tokens {
                        conversation_history.push((role.to_string(), text.to_string()));
                        used_tokens += tokens;
                    } else {
                        break; // Não cabe mais
                    }
                }
            }
        }

        // 4. Selecionar eventos para timeline (resumo)
        for event in recent_events.iter().take(15) {
            let event_summary = self.summarize_event(event);
            let tokens = self.estimate_tokens(&event_summary);
            
            if used_tokens + tokens < available_tokens * 3 / 4 {
                selected_events.push(event.clone());
                used_tokens += tokens;
            }
        }

        Ok(ContextWindow {
            conversation_history,
            selected_events,
            last_handover: last_handover.cloned(),
            estimated_tokens: used_tokens,
        })
    }

    /// Resume um evento para economizar tokens
    fn summarize_event(&self, event: &UblEvent) -> String {
        match event.event_type {
            EventType::MessageSent => {
                event.payload.get("text")
                    .and_then(|v| v.as_str())
                    .map(|s| s.chars().take(150).collect::<String>())
                    .unwrap_or_default()
            }
            EventType::CodeChanged => {
                format!(
                    "Modificou: {}",
                    event.payload.get("file_path")
                        .and_then(|v| v.as_str())
                        .unwrap_or("arquivo")
                )
            }
            EventType::CodeRead => {
                format!(
                    "Leu: {}",
                    event.payload.get("file_path")
                        .and_then(|v| v.as_str())
                        .unwrap_or("arquivo")
                )
            }
            EventType::CmdExecuted => {
                format!(
                    "Executou: {}",
                    event.payload.get("command")
                        .and_then(|v| v.as_str())
                        .unwrap_or("comando")
                )
            }
            EventType::Error => {
                format!(
                    "Erro: {}",
                    event.payload.get("error")
                        .and_then(|v| v.as_str())
                        .unwrap_or("erro desconhecido")
                        .chars()
                        .take(100)
                        .collect::<String>()
                )
            }
            EventType::Handover => {
                "Handover gerado".to_string()
            }
        }
    }
}

/// Context window otimizado
pub struct ContextWindow {
    pub conversation_history: Vec<(String, String)>, // (role, content)
    pub selected_events: Vec<UblEvent>,
    pub last_handover: Option<UblEvent>,
    pub estimated_tokens: usize,
}

impl ContextWindow {
    /// Constrói o texto do contexto para o prompt
    pub fn build_prompt_text(&self) -> String {
        let mut text = String::new();

        // 1. Handover (resumo de contexto antigo)
        if let Some(handover) = &self.last_handover {
            if let Some(summary) = handover.payload.get("summary").and_then(|v| v.as_str()) {
                text.push_str("## 📋 Resumo da Sessão Anterior (Handover)\n\n");
                text.push_str(summary);
                text.push_str("\n\n---\n\n");
            }
        }

        // 2. Timeline de eventos importantes
        if !self.selected_events.is_empty() {
            text.push_str("## 📜 Timeline de Ações Recentes\n\n");
            for event in self.selected_events.iter().rev().take(10) {
                let role_str = match event.role {
                    ActorRole::User => "👤 Usuário",
                    ActorRole::Agent => "🤖 Ricardo",
                    ActorRole::System => "⚙️ Sistema",
                };

                let summary = match event.event_type {
                    EventType::CodeChanged => {
                        format!(
                            "Modificou: {}",
                            event.payload.get("file_path")
                                .and_then(|v| v.as_str())
                                .unwrap_or("arquivo")
                        )
                    }
                    EventType::CodeRead => {
                        format!(
                            "Leu: {}",
                            event.payload.get("file_path")
                                .and_then(|v| v.as_str())
                                .unwrap_or("arquivo")
                        )
                    }
                    EventType::CmdExecuted => {
                        format!(
                            "Executou: {}",
                            event.payload.get("command")
                                .and_then(|v| v.as_str())
                                .unwrap_or("comando")
                        )
                    }
                    _ => continue,
                };

                text.push_str(&format!("- {}: {}\n", role_str, summary));
            }
            text.push_str("\n");
        }

        // 3. Histórico de conversa (últimas mensagens)
        if !self.conversation_history.is_empty() {
            text.push_str("## 💬 Histórico de Conversa\n\n");
            for (role, content) in self.conversation_history.iter().rev().take(10) {
                let role_emoji = if role == "user" { "👤" } else { "🤖" };
                text.push_str(&format!("{} {}: {}\n", role_emoji, role, content));
            }
        }

        text
    }
}

