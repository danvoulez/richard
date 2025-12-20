use crate::error::AppError;
use crate::domain::io::Sandbox;
use crate::domain::ubl::{LedgerService, NewEventDto, EventType, ActorRole};
use serde_json::json;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use tokio::process::Command;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::Mutex;
use uuid::Uuid;
use std::collections::VecDeque;

/// Terminal interativo dedicado para o Ricardo
/// Mantém estado de sessão, working directory, e histórico de comandos
#[derive(Clone)]
pub struct RicardoTerminal {
    sandbox: Arc<Sandbox>,
    ledger: Arc<LedgerService>,
    agent_id: Uuid,
    working_dir: Arc<Mutex<PathBuf>>,
    command_history: Arc<Mutex<VecDeque<String>>>,
    max_history: usize,
}

impl RicardoTerminal {
    pub fn new(
        sandbox: Arc<Sandbox>,
        ledger: Arc<LedgerService>,
        agent_id: Uuid,
    ) -> Self {
        Self {
            sandbox,
            ledger,
            agent_id,
            working_dir: Arc::new(Mutex::new(PathBuf::from("."))),
            command_history: Arc::new(Mutex::new(VecDeque::new())),
            max_history: 100,
        }
    }

    /// Executa um comando no terminal interativo
    /// Retorna um stream de output em tempo real
    pub async fn execute_command(
        &self,
        project_id: &str,
        command: &str,
    ) -> Result<TerminalOutput, AppError> {
        // Parse comando
        let parts: Vec<&str> = command.trim().split_whitespace().collect();
        if parts.is_empty() {
            return Err(AppError::Validation("Comando vazio".into()));
        }

        let cmd = parts[0];
        let args: Vec<String> = parts[1..].iter().map(|s| s.to_string()).collect();

        // Validar comando permitido
        if !self.sandbox.is_command_allowed(cmd) {
            return Err(AppError::Validation(format!("Comando não permitido: {}", cmd)));
        }

        // Adicionar ao histórico
        {
            let mut history = self.command_history.lock().await;
            history.push_back(command.to_string());
            if history.len() > self.max_history {
                history.pop_front();
            }
        }

        // Obter working directory atual
        let current_dir = {
            let wd = self.working_dir.lock().await;
            self.sandbox.get_root().join(&*wd)
        };

        // Executar comando com stream de output
        let mut process = Command::new(cmd)
            .args(&args)
            .current_dir(&current_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(AppError::System)?;

        // Capturar stdout e stderr em paralelo
        let stdout = process.stdout.take().unwrap();
        let stderr = process.stderr.take().unwrap();

        let mut stdout_reader = BufReader::new(stdout).lines();
        let mut stderr_reader = BufReader::new(stderr).lines();

        let mut stdout_lines = Vec::new();
        let mut stderr_lines = Vec::new();

        // Ler output em tempo real
        loop {
            tokio::select! {
                Ok(Some(line)) = stdout_reader.next_line() => {
                    stdout_lines.push(line.clone());
                    // Aqui você poderia enviar via WebSocket em tempo real
                    tracing::debug!("[TERMINAL STDOUT] {}", line);
                }
                Ok(Some(line)) = stderr_reader.next_line() => {
                    stderr_lines.push(line.clone());
                    tracing::debug!("[TERMINAL STDERR] {}", line);
                }
                else => break,
            }
        }

        // Aguardar processo terminar
        let status = process.wait().await.map_err(AppError::System)?;
        let exit_code = status.code();

        let stdout_text = stdout_lines.join("\n");
        let stderr_text = stderr_lines.join("\n");
        let success = status.success();

        // Registrar no ledger
        let working_dir_str = {
            let wd = self.working_dir.lock().await;
            wd.to_string_lossy().to_string()
        };
        
        self.ledger.record(NewEventDto {
            project_id: project_id.to_string(),
            actor_id: self.agent_id,
            role: ActorRole::Agent,
            event_type: EventType::CmdExecuted,
            payload: json!({
                "command": command,
                "stdout": stdout_text.clone(),
                "stderr": stderr_text.clone(),
                "exit_code": exit_code,
                "success": success,
                "working_dir": working_dir_str,
            }),
        }).await?;

        Ok(TerminalOutput {
            command: command.to_string(),
            stdout: stdout_text,
            stderr: stderr_text,
            exit_code,
            success,
        })
    }

    /// Muda o working directory do terminal
    pub async fn change_directory(&self, path: &str) -> Result<String, AppError> {
        let target = self.sandbox.get_root().join(path);
        let canonical = target.canonicalize()
            .map_err(|_| AppError::Validation(format!("Diretório inválido: {}", path)))?;

        if !canonical.starts_with(self.sandbox.get_root()) {
            return Err(AppError::Validation("Tentativa de sair do sandbox".into()));
        }

        let relative_path = canonical
            .strip_prefix(self.sandbox.get_root())
            .map_err(|_| AppError::Logic("Erro ao calcular caminho relativo".into()))?
            .to_path_buf();

        {
            let mut wd = self.working_dir.lock().await;
            *wd = relative_path.clone();
        }

        Ok(format!("Diretório alterado para: {}", relative_path.to_string_lossy()))
    }

    /// Retorna o working directory atual
    pub async fn get_working_dir(&self) -> PathBuf {
        let wd = self.working_dir.lock().await;
        wd.clone()
    }

    /// Retorna o histórico de comandos
    pub async fn get_history(&self) -> Vec<String> {
        let history = self.command_history.lock().await;
        history.iter().cloned().collect()
    }

    /// Limpa o histórico
    pub async fn clear_history(&self) {
        let mut history = self.command_history.lock().await;
        history.clear();
    }

    /// Executa um comando e retorna apenas o resultado (compatibilidade com run_command antigo)
    pub async fn run_command_simple(
        &self,
        project_id: &str,
        command: &str,
    ) -> Result<String, AppError> {
        let output = self.execute_command(project_id, command).await?;
        
        let result = if output.success {
            json!({
                "success": true,
                "stdout": output.stdout,
                "stderr": output.stderr
            })
        } else {
            json!({
                "success": false,
                "stdout": output.stdout,
                "stderr": output.stderr,
                "exit_code": output.exit_code
            })
        };

        Ok(serde_json::to_string(&result)?)
    }
}

/// Output de um comando executado no terminal
#[derive(Debug, Clone)]
pub struct TerminalOutput {
    pub command: String,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub success: bool,
}

