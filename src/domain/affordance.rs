use crate::error::AppError;
use serde_json::{Value, json};

pub struct AffordanceManager;

impl AffordanceManager {
    /// Valida se uma ação é permitida antes de executar
    pub fn validate_action(tool_name: &str, params: &Value) -> Result<(), AppError> {
        match tool_name {
            "read_file" => {
                let path = params.get("path")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| AppError::Validation("read_file requer parâmetro 'path'".into()))?;
                
                if path.contains("..") {
                    return Err(AppError::Validation("Path traversal não permitido".into()));
                }
                
                Ok(())
            }
            
            "write_file" => {
                let path = params.get("path")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| AppError::Validation("write_file requer parâmetro 'path'".into()))?;
                
                if path.contains("..") {
                    return Err(AppError::Validation("Path traversal não permitido".into()));
                }

                // Bloquear arquivos críticos do sistema
                let blocked = [
                    ".git/config",
                    "Cargo.lock",
                    "target/",
                ];
                
                for blocked_path in &blocked {
                    if path.contains(blocked_path) {
                        return Err(AppError::Validation(
                            format!("Não é permitido modificar: {}", blocked_path)
                        ));
                    }
                }
                
                Ok(())
            }
            
            "run_command" => {
                let command = params.get("command")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| AppError::Validation("run_command requer parâmetro 'command'".into()))?;
                
                // Comandos perigosos
                let dangerous = [
                    "rm", "rmdir", "del", "format", "mkfs",
                    "dd", "shutdown", "reboot", "sudo",
                ];
                
                for dangerous_cmd in &dangerous {
                    if command.starts_with(dangerous_cmd) {
                        return Err(AppError::Validation(
                            format!("Comando perigoso não permitido: {}", dangerous_cmd)
                        ));
                    }
                }
                
                Ok(())
            }
            
            "change_directory" => {
                let path = params.get("path")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| AppError::Validation("change_directory requer parâmetro 'path'".into()))?;
                
                if path.contains("..") {
                    return Err(AppError::Validation("Path traversal não permitido".into()));
                }
                
                Ok(())
            }
            
            "list_files" => {
                // Sempre permitido, apenas listagem
                Ok(())
            }
            
            _ => Err(AppError::Validation(
                format!("Ferramenta desconhecida: {}", tool_name)
            )),
        }
    }

    /// Retorna a lista de ferramentas disponíveis para a LLM
    pub fn get_available_tools() -> Vec<Value> {
        vec![
            json!({
                "type": "function",
                "function": {
                    "name": "read_file",
                    "description": "Lê o conteúdo de um arquivo do projeto",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "path": {
                                "type": "string",
                                "description": "Caminho relativo do arquivo a ser lido"
                            }
                        },
                        "required": ["path"]
                    }
                }
            }),
            json!({
                "type": "function",
                "function": {
                    "name": "write_file",
                    "description": "Escreve ou modifica um arquivo do projeto",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "path": {
                                "type": "string",
                                "description": "Caminho relativo do arquivo a ser escrito"
                            },
                            "content": {
                                "type": "string",
                                "description": "Conteúdo completo do arquivo"
                            }
                        },
                        "required": ["path", "content"]
                    }
                }
            }),
            json!({
                "type": "function",
                "function": {
                    "name": "list_files",
                    "description": "Lista arquivos em um diretório",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "path": {
                                "type": "string",
                                "description": "Caminho do diretório (padrão: raiz do projeto)"
                            }
                        },
                        "required": []
                    }
                }
            }),
            json!({
                "type": "function",
                "function": {
                    "name": "run_command",
                    "description": "Executa um comando no terminal interativo do Ricardo (cargo, git, etc). O terminal mantém estado e histórico.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "command": {
                                "type": "string",
                                "description": "Comando completo a ser executado (ex: 'cargo check', 'git status'). O terminal mantém working directory entre comandos."
                            }
                        },
                        "required": ["command"]
                    }
                }
            }),
            json!({
                "type": "function",
                "function": {
                    "name": "change_directory",
                    "description": "Muda o working directory do terminal interativo do Ricardo",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "path": {
                                "type": "string",
                                "description": "Caminho relativo para o novo diretório"
                            }
                        },
                        "required": ["path"]
                    }
                }
            }),
        ]
    }
}

