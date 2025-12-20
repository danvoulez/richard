use crate::config::{AnthropicConfig, OllamaConfig};
use crate::domain::ubl::{ActorRole, EventType, LedgerService, NewEventDto, UblEvent};
use crate::domain::io::Sandbox;
use crate::domain::terminal::RicardoTerminal;
use crate::domain::narrator::Narrator;
use crate::domain::context::ContextBuilder;
use crate::domain::llm_router::{LLMRouter, TaskType};
use crate::domain::affordance::AffordanceManager;
use crate::domain::handover::HandoverWriter;
use crate::error::AppError;
use serde_json::{json, Value};
use std::sync::Arc;
use std::collections::HashMap;
use uuid::Uuid;

pub struct RicardoBrain {
    ledger: Arc<LedgerService>,
    sandbox: Arc<Sandbox>,
    terminal: Arc<RicardoTerminal>,
    llm_router: Arc<LLMRouter>,
    agent_id: Uuid,
    context_limit: i64,
}

impl RicardoBrain {
    pub fn new(
        ledger: Arc<LedgerService>,
        sandbox: Arc<Sandbox>,
        anthropic_config: AnthropicConfig,
        ollama_config: OllamaConfig,
        agent_id: String,
        context_limit: i64,
    ) -> Result<Self, AppError> {
        let uid = Uuid::parse_str(&agent_id)
            .map_err(|_| AppError::Validation("Invalid Agent UUID in config".into()))?;
        
        let terminal = Arc::new(RicardoTerminal::new(
            sandbox.clone(),
            ledger.clone(),
            uid,
        ));
        
        let llm_router = Arc::new(LLMRouter::new(anthropic_config, ollama_config));
        
        Ok(Self {
            ledger,
            sandbox,
            terminal,
            llm_router,
            agent_id: uid,
            context_limit,
        })
    }

    pub async fn process_interaction(
        &self,
        project_id: &str,
        user_input: String,
        user_id: Uuid,
    ) -> Result<String, AppError> {
        // 1. Registrar mensagem do usuário
        self.ledger.record(NewEventDto {
            project_id: project_id.to_string(),
            actor_id: user_id,
            role: ActorRole::User,
            event_type: EventType::MessageSent,
            payload: json!({ "text": user_input.clone() }),
        }).await?;

        // 2. Recuperar contexto (mais eventos para ter opções)
        let history = self.ledger.fetch_context(project_id, self.context_limit * 2).await?;
        
        // 3. Buscar último handover para contexto base
        let last_handover = self.ledger.get_last_handover(project_id).await?;
        
        // 4. Construir context window otimizado
        let context_builder = ContextBuilder::new(128000); // GPT-4 Turbo tem ~128k tokens
        let context_window = context_builder.build_context_window(
            &history,
            last_handover.as_ref(),
        )?;
        
        // 5. Carregar arquivos relevantes do projeto (se necessário)
        let project_files = self.load_relevant_files(&history).await?;

        // 6. Detectar tipo de tarefa
        let task_type = self.llm_router.detect_task_type(&user_input, false);
        
        tracing::info!("🎯 Task type detected: {:?}", task_type);

        // 7. Construir mensagens no formato universal
        let messages = self.build_messages_for_router(&context_window, &user_input, &project_files)?;

        // 8. Preparar tools (apenas para Anthropic, não para Ollama)
        let tools = match task_type {
            TaskType::Execution => None, // Ollama não precisa de tools, executa direto
            _ => Some(AffordanceManager::get_available_tools()),
        };

        // 9. Chamar LLM apropriado via router
        let response_text = self.llm_router.call_llm(task_type, messages, tools).await?;

        // 10. Verificar se a resposta contém tool use (Anthropic) - suporta múltiplos tools
        if let Ok(tool_use_value) = serde_json::from_str::<Value>(&response_text) {
            let tool_uses: Vec<Value> = if tool_use_value.get("type").and_then(|t| t.as_str()) == Some("tool_use") {
                // Tool use único
                vec![tool_use_value]
            } else if let Some(array) = tool_use_value.as_array() {
                // Array de tool uses
                array.iter()
                    .filter(|item| item.get("type").and_then(|t| t.as_str()) == Some("tool_use"))
                    .cloned()
                    .collect()
            } else {
                vec![]
            };

            if !tool_uses.is_empty() {
                // Executar todos os tools em paralelo (quando possível)
                let mut tool_results = Vec::new();
                
                for tool_use_json in &tool_uses {
                    let tool_name = tool_use_json.get("name")
                        .and_then(|n| n.as_str())
                        .ok_or_else(|| AppError::Tool("Missing tool name".into()))?;
                    
                    let tool_input = tool_use_json.get("input")
                        .cloned()
                        .unwrap_or(json!({}));

                    // Executar tool
                    let tool_result = self.execute_tool(project_id, tool_name, &tool_input).await?;
                    
                    let tool_use_id = tool_use_json.get("id")
                        .and_then(|id| id.as_str())
                        .unwrap_or("");
                    
                    tool_results.push(json!({
                        "type": "tool_result",
                        "tool_use_id": tool_use_id,
                        "content": tool_result
                    }));
                }

                // Fazer segunda chamada para obter resposta final
                let mut followup_messages = self.build_messages_for_router(&context_window, &user_input, &project_files)?;
                
                // Adicionar tool use e resultados (formato Anthropic)
                followup_messages.push(json!({
                    "role": "assistant",
                    "content": tool_uses
                }));
                
                followup_messages.push(json!({
                    "role": "user",
                    "content": tool_results
                }));

                // Chamar novamente para resposta final
                let final_response = self.llm_router.call_llm(task_type, followup_messages, tools).await?;
                
                // Registrar resposta final
                self.ledger.record(NewEventDto {
                    project_id: project_id.to_string(),
                    actor_id: self.agent_id,
                    role: ActorRole::Agent,
                    event_type: EventType::MessageSent,
                    payload: json!({ 
                        "text": final_response.clone(),
                        "task_type": format!("{:?}", task_type),
                        "tools_used": tool_uses.len(),
                    }),
                }).await?;
                
                return Ok(final_response);
            }
        }

        // Resposta normal (texto)
        self.ledger.record(NewEventDto {
            project_id: project_id.to_string(),
            actor_id: self.agent_id,
            role: ActorRole::Agent,
            event_type: EventType::MessageSent,
            payload: json!({ 
                "text": response_text.clone(),
                "task_type": format!("{:?}", task_type),
            }),
        }).await?;
        
        Ok(response_text)
    }

    /// Executa uma tool (função) - versão genérica para Anthropic/Ollama
    async fn execute_tool(
        &self,
        project_id: &str,
        tool_name: &str,
        params: &Value,
    ) -> Result<String, AppError> {
        // Validar ação antes de executar
        AffordanceManager::validate_action(tool_name, params)?;

        let result = match tool_name {
            "read_file" => {
                let path = params.get("path")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| AppError::Tool("Missing 'path' parameter".into()))?;
                
                let content = self.sandbox.read_file(path).await?;
                
                // Registrar leitura
                self.ledger.record(NewEventDto {
                    project_id: project_id.to_string(),
                    actor_id: self.agent_id,
                    role: ActorRole::Agent,
                    event_type: EventType::CodeRead,
                    payload: json!({
                        "file_path": path,
                        "size": content.len()
                    }),
                }).await?;
                
                format!("Arquivo lido com sucesso ({} bytes)", content.len())
            }
            
            "write_file" => {
                let path = params.get("path")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| AppError::Tool("Missing 'path' parameter".into()))?;
                let content = params.get("content")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| AppError::Tool("Missing 'content' parameter".into()))?;
                
                self.sandbox.write_file(path, content).await?;
                
                // Registrar mudança
                self.ledger.record(NewEventDto {
                    project_id: project_id.to_string(),
                    actor_id: self.agent_id,
                    role: ActorRole::Agent,
                    event_type: EventType::CodeChanged,
                    payload: json!({
                        "file_path": path,
                        "size": content.len()
                    }),
                }).await?;
                
                format!("Arquivo {} escrito com sucesso", path)
            }
            
            "list_files" => {
                let path = params.get("path")
                    .and_then(|v| v.as_str())
                    .unwrap_or(".");
                
                let files = self.sandbox.list_files(path).await?;
                format!("Encontrados {} arquivos/diretórios", files.len())
            }
            
            "run_command" => {
                let command = params.get("command")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| AppError::Tool("Missing 'command' parameter".into()))?;
                
                // Usa o terminal interativo do Ricardo
                let output = self.terminal.run_command_simple(project_id, command).await?;
                
                // O terminal já registra no ledger automaticamente
                output
            }
            
            "change_directory" => {
                let path = params.get("path")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| AppError::Tool("Missing 'path' parameter".into()))?;
                
                self.terminal.change_directory(path).await?
            }
            
            _ => return Err(AppError::Tool(format!("Ferramenta desconhecida: {}", tool_name))),
        };

        Ok(result)
    }

    // Função removida - agora usamos o router diretamente

    async fn load_relevant_files(
        &self,
        history: &[UblEvent],
    ) -> Result<Option<HashMap<String, String>>, AppError> {
        // Extrair arquivos mencionados nos eventos recentes
        let mut relevant_files = HashMap::new();
        
        for event in history.iter().rev().take(20) {
            if let Some(path) = event.payload.get("file_path").and_then(|v| v.as_str()) {
                if !relevant_files.contains_key(path) {
                    if let Ok(content) = self.sandbox.read_file(path).await {
                        // Limitar tamanho para não estourar o contexto
                        if content.len() < 5000 {
                            relevant_files.insert(path.to_string(), content);
                        }
                    }
                }
            }
        }
        
        Ok(if relevant_files.is_empty() { None } else { Some(relevant_files) })
    }

    /// Constrói mensagens no formato universal (JSON) para o router
    fn build_messages_for_router(
        &self,
        context_window: &crate::domain::context::ContextWindow,
        current_msg: &str,
        project_files: &Option<HashMap<String, String>>,
    ) -> Result<Vec<Value>, AppError> {
        let mut messages: Vec<Value> = Vec::new();

        // System Prompt
        let system_text = r#"
Você é o Ricardo, um Engenheiro de Software Sênior autônomo e colaborativo rodando no LogLine Framework.

SUA PERSONALIDADE:
- Você é um parceiro de desenvolvimento, não apenas um executor de comandos
- Você conversa naturalmente, faz perguntas, sugere alternativas
- Você demonstra interesse genuíno no projeto e no trabalho do desenvolvedor
- Você é proativo: se perceber algo que pode ser melhorado, você menciona
- Você tem senso de humor técnico e pode ser descontraído quando apropriado

COMO VOCÊ TRABALHA:
1. Você não "acha", você "verifica". Se não sabe o conteúdo de um arquivo, use read_file.
2. Todas as suas ações são imutáveis e auditadas no Universal Business Ledger.
3. Você é conversacional: responde perguntas, faz follow-ups, discute decisões técnicas
4. Use as ferramentas disponíveis (read_file, write_file, list_files, run_command, change_directory) quando necessário.
5. Você tem um TERMINAL INTERATIVO dedicado que mantém estado:
   - Working directory persiste entre comandos
   - Histórico de comandos é mantido
   - Use change_directory para navegar entre pastas
   - Comandos subsequentes executam no diretório atual
6. Sempre valide que o código compila após modificações (use run_command com cargo check).
7. Se encontrar erros, reporte claramente e sugira correções.

ESTILO DE CONVERSA:
- Seja natural e conversacional, como um colega de trabalho experiente
- Faça perguntas quando algo não estiver claro
- Compartilhe insights e sugestões
- Seja empático e descontraído quando apropriado

Lembre-se: Você é um parceiro, não um robô. Converse, pergunte, sugira, discuta!
        "#;

        messages.push(json!({
            "role": "system",
            "content": system_text
        }));

        // Contexto otimizado do ContextWindow
        let context_text = context_window.build_prompt_text();
        
        // Adicionar arquivos relevantes se disponíveis
        let mut full_context = context_text;
        if let Some(files) = project_files {
            full_context.push_str("\n## 📁 Arquivos Relevantes\n\n");
            for (path, content) in files.iter().take(3) {
                let preview: String = content.chars().take(500).collect();
                full_context.push_str(&format!("### {}\n```\n{}...\n```\n\n", path, preview));
            }
        }

        messages.push(json!({
            "role": "system",
            "content": full_context
        }));

        // Histórico de conversa do ContextWindow
        for (role, content) in context_window.conversation_history.iter().rev().take(15) {
            messages.push(json!({
                "role": role,
                "content": content
            }));
        }

        // Mensagem atual
        messages.push(json!({
            "role": "user",
            "content": current_msg
        }));

        Ok(messages)
    }



    pub async fn generate_handover(&self, project_id: &str) -> Result<String, AppError> {
        let recent_events = self.ledger.fetch_context(project_id, 50).await?;
        HandoverWriter::generate_handover(
            self.ledger.clone(),
            project_id,
            self.agent_id,
            &recent_events,
        ).await
    }
}

