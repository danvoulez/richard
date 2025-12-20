use crate::error::AppError;
use crate::config::{AnthropicConfig, OllamaConfig};
use serde_json::{json, Value};
use reqwest::Client;
use std::sync::Arc;

/// Tipo de tarefa detectado
#[derive(Debug, Clone, PartialEq)]
pub enum TaskType {
    Chat,           // Conversa natural
    Planning,       // Planejamento complexo, reasoning
    Execution,      // Execução de código/comandos
}

/// Router inteligente que decide qual LLM usar
pub struct LLMRouter {
    anthropic_config: AnthropicConfig,
    ollama_config: OllamaConfig,
    http_client: Client,
}

impl LLMRouter {
    pub fn new(anthropic_config: AnthropicConfig, ollama_config: OllamaConfig) -> Self {
        Self {
            anthropic_config,
            ollama_config,
            http_client: Client::new(),
        }
    }

    /// Detecta o tipo de tarefa baseado na mensagem e contexto
    pub fn detect_task_type(&self, message: &str, has_function_call: bool) -> TaskType {
        let msg_lower = message.to_lowercase();

        // Se há function call, é execução
        if has_function_call {
            return TaskType::Execution;
        }

        // Palavras-chave de planejamento
        let planning_keywords = [
            "planejar", "estratégia", "arquitetura", "design", "como fazer",
            "melhor abordagem", "sugira", "analise", "avalie", "compare",
            "refatore", "otimize", "melhore", "reestruture",
        ];

        // Palavras-chave de execução
        let execution_keywords = [
            "execute", "rode", "faça", "crie", "adicione", "modifique",
            "escreva", "implemente", "compile", "teste", "valide",
            "run", "create", "add", "write", "implement",
        ];

        // Verifica planejamento (mensagens mais longas ou com keywords)
        if message.len() > 200 || planning_keywords.iter().any(|kw| msg_lower.contains(kw)) {
            return TaskType::Planning;
        }

        // Verifica execução
        if execution_keywords.iter().any(|kw| msg_lower.contains(kw)) {
            return TaskType::Execution;
        }

        // Default: Chat
        TaskType::Chat
    }

    /// Chama o LLM apropriado baseado no tipo de tarefa
    pub async fn call_llm(
        &self,
        task_type: TaskType,
        messages: Vec<Value>,
        tools: Option<Vec<Value>>,
    ) -> Result<String, AppError> {
        match task_type {
            TaskType::Chat => {
                self.call_anthropic_sonnet(messages, tools).await
            }
            TaskType::Planning => {
                self.call_anthropic_opus(messages, tools).await
            }
            TaskType::Execution => {
                self.call_ollama(messages).await
            }
        }
    }

    /// Converte tools do formato OpenAI para Anthropic
    /// Suporta o formato completo da API Anthropic com input_schema detalhado
    fn convert_tools_for_anthropic(&self, tools: Vec<Value>) -> Vec<Value> {
        tools.iter()
            .filter_map(|t| {
                // Suporta tanto formato OpenAI (com "function") quanto formato direto
                let function_def = t.get("function").or_else(|| Some(t)).unwrap();
                
                let name = function_def.get("name")
                    .and_then(|n| n.as_str())
                    .unwrap_or("");
                
                if name.is_empty() {
                    return None;
                }
                
                let description = function_def.get("description")
                    .and_then(|d| d.as_str())
                    .unwrap_or("");
                
                // Extrair parameters/input_schema
                let parameters = function_def.get("parameters")
                    .or_else(|| function_def.get("input_schema"))
                    .cloned()
                    .unwrap_or(json!({}));
                
                // Garantir que input_schema tenha type se não tiver
                let mut input_schema = parameters;
                if !input_schema.is_object() || !input_schema.get("type").is_some() {
                    input_schema = json!({
                        "type": "object",
                        "properties": input_schema.get("properties").cloned().unwrap_or(json!({})),
                        "required": input_schema.get("required").cloned().unwrap_or(json!([]))
                    });
                }
                
                Some(json!({
                    "name": name,
                    "description": description,
                    "input_schema": input_schema
                }))
            })
            .collect()
    }

    /// Chama Anthropic Sonnet para chat (Claude Sonnet 4.5)
    /// Usa a versão mais recente da API (2024-06-20) com suporte completo a tool use
    async fn call_anthropic_sonnet(
        &self,
        messages: Vec<Value>,
        tools: Option<Vec<Value>>,
    ) -> Result<String, AppError> {
        let mut body = json!({
            "model": self.anthropic_config.chat_model,
            "max_tokens": 8192, // Aumentado para suportar respostas mais longas
            "messages": messages,
        });

        if let Some(tools) = tools {
            let converted_tools = self.convert_tools_for_anthropic(tools);
            if !converted_tools.is_empty() {
                body["tools"] = json!(converted_tools);
            }
        }

        let response = self.http_client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.anthropic_config.api_key)
            .header("anthropic-version", "2024-06-20") // Versão mais recente da API
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::OpenAI(format!("Anthropic API error: {}", e)))?;

        // Verificar status HTTP
        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AppError::OpenAI(format!(
                "Anthropic API returned error {}: {}",
                status, error_text
            )));
        }

        let response_json: Value = response.json().await
            .map_err(|e| AppError::OpenAI(format!("Failed to parse Anthropic response: {}", e)))?;

        // Verificar se há tool use (function calling) - suporta múltiplos tools
        if let Some(content_array) = response_json.get("content").and_then(|c| c.as_array()) {
            // Coletar todos os tool_use (pode haver múltiplos)
            let tool_uses: Vec<&Value> = content_array.iter()
                .filter(|item| item.get("type").and_then(|t| t.as_str()) == Some("tool_use"))
                .collect();
            
            if !tool_uses.is_empty() {
                // Se houver múltiplos tools, retornar array; se apenas um, retornar objeto único
                if tool_uses.len() == 1 {
                    return Ok(json!(tool_uses[0]).to_string());
                } else {
                    return Ok(json!(tool_uses).to_string());
                }
            }
            
            // Caso contrário, extrair texto (pode haver múltiplos blocos de texto)
            let text_parts: Vec<String> = content_array.iter()
                .filter_map(|item| {
                    if item.get("type").and_then(|t| t.as_str()) == Some("text") {
                        item.get("text").and_then(|t| t.as_str()).map(|s| s.to_string())
                    } else {
                        None
                    }
                })
                .collect();
            
            if !text_parts.is_empty() {
                return Ok(text_parts.join("\n\n"));
            }
        }
        
        Err(AppError::OpenAI("Invalid Anthropic response format: no content found".into()))
    }

    /// Chama Anthropic Opus para planejamento (Claude Opus 4.5)
    /// Usa a versão mais recente da API (2024-06-20) com suporte completo a tool use
    async fn call_anthropic_opus(
        &self,
        messages: Vec<Value>,
        tools: Option<Vec<Value>>,
    ) -> Result<String, AppError> {
        let mut body = json!({
            "model": self.anthropic_config.planning_model,
            "max_tokens": 16384, // Aumentado para planejamento complexo
            "messages": messages,
        });

        if let Some(tools) = tools {
            let converted_tools = self.convert_tools_for_anthropic(tools);
            if !converted_tools.is_empty() {
                body["tools"] = json!(converted_tools);
            }
        }

        let response = self.http_client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.anthropic_config.api_key)
            .header("anthropic-version", "2024-06-20") // Versão mais recente da API
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::OpenAI(format!("Anthropic API error: {}", e)))?;

        // Verificar status HTTP
        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AppError::OpenAI(format!(
                "Anthropic API returned error {}: {}",
                status, error_text
            )));
        }

        let response_json: Value = response.json().await
            .map_err(|e| AppError::OpenAI(format!("Failed to parse Anthropic response: {}", e)))?;

        // Verificar se há tool use (function calling) - suporta múltiplos tools
        if let Some(content_array) = response_json.get("content").and_then(|c| c.as_array()) {
            // Coletar todos os tool_use (pode haver múltiplos)
            let tool_uses: Vec<&Value> = content_array.iter()
                .filter(|item| item.get("type").and_then(|t| t.as_str()) == Some("tool_use"))
                .collect();
            
            if !tool_uses.is_empty() {
                // Se houver múltiplos tools, retornar array; se apenas um, retornar objeto único
                if tool_uses.len() == 1 {
                    return Ok(json!(tool_uses[0]).to_string());
                } else {
                    return Ok(json!(tool_uses).to_string());
                }
            }
            
            // Caso contrário, extrair texto (pode haver múltiplos blocos de texto)
            let text_parts: Vec<String> = content_array.iter()
                .filter_map(|item| {
                    if item.get("type").and_then(|t| t.as_str()) == Some("text") {
                        item.get("text").and_then(|t| t.as_str()).map(|s| s.to_string())
                    } else {
                        None
                    }
                })
                .collect();
            
            if !text_parts.is_empty() {
                return Ok(text_parts.join("\n\n"));
            }
        }
        
        Err(AppError::OpenAI("Invalid Anthropic response format: no content found".into()))
    }

    /// Chama Ollama via smart-proxy para execução
    async fn call_ollama(&self, messages: Vec<Value>) -> Result<String, AppError> {
        // Converter mensagens para formato Ollama
        let mut ollama_messages = Vec::new();
        for msg in messages {
            if let Some(role) = msg.get("role").and_then(|r| r.as_str()) {
                if let Some(content) = msg.get("content").and_then(|c| c.as_str()) {
                    ollama_messages.push(json!({
                        "role": role,
                        "content": content
                    }));
                }
            }
        }

        let body = json!({
            "model": "", // Smart proxy escolhe automaticamente
            "messages": ollama_messages,
            "stream": false,
        });

        let response = self.http_client
            .post(format!("{}/api/chat", self.ollama_config.proxy_url))
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::OpenAI(format!("Ollama proxy error: {}", e)))?;

        let response_json: Value = response.json().await
            .map_err(|e| AppError::OpenAI(format!("Failed to parse Ollama response: {}", e)))?;

        if let Some(message) = response_json.get("message")
            .and_then(|m| m.get("content"))
            .and_then(|c| c.as_str())
        {
            Ok(message.to_string())
        } else {
            Err(AppError::OpenAI("Invalid Ollama response format".into()))
        }
    }
}

