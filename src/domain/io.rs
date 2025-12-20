use crate::error::AppError;
use crate::config::RicardoConfig;
use std::path::{Path, PathBuf};
use tokio::fs;
use tokio::process::Command;
use serde_json::json;

#[derive(Clone)]
pub struct Sandbox {
    root_dir: PathBuf,
    max_file_size: usize,
    allowed_commands: Vec<String>,
}

impl Sandbox {
    pub fn new(root: String) -> Self {
        let root_path = PathBuf::from(&root);
        let canonical = root_path.canonicalize().unwrap_or_else(|_| {
            tracing::warn!("Workspace root não encontrado, usando diretório atual");
            PathBuf::from(".")
        });
        
        Self {
            root_dir: canonical,
            max_file_size: 1024 * 1024, // 1MB default
            allowed_commands: vec![
                "cargo".to_string(),
                "git".to_string(),
                "ls".to_string(),
                "cat".to_string(),
                "echo".to_string(),
                "find".to_string(),
                "grep".to_string(),
            ],
        }
    }

    pub fn with_config(mut self, config: RicardoConfig) -> Self {
        self.max_file_size = config.max_file_size;
        self.allowed_commands = config.allowed_commands;
        self
    }

    fn validate_path(&self, path_str: &str) -> Result<PathBuf, AppError> {
        if path_str.contains("..") {
            return Err(AppError::Validation("Path traversal detected".into()));
        }

        let target = self.root_dir.join(path_str);
        let canonical = target.canonicalize()
            .map_err(|_| AppError::Validation(format!("Caminho inválido ou inexistente: {}", path_str)))?;

        if !canonical.starts_with(&self.root_dir) {
            return Err(AppError::Validation("Acesso negado: Tentativa de sair do Sandbox".into()));
        }
        Ok(canonical)
    }

    pub async fn read_file(&self, path: &str) -> Result<String, AppError> {
        let safe_path = self.validate_path(path)?;
        
        let metadata = fs::metadata(&safe_path).await?;
        if metadata.len() > self.max_file_size as u64 {
            return Err(AppError::Validation(format!(
                "Arquivo muito grande: {} bytes (máximo: {})",
                metadata.len(),
                self.max_file_size
            )));
        }

        fs::read_to_string(safe_path).await.map_err(AppError::System)
    }

    pub async fn write_file(&self, path: &str, content: &str) -> Result<(), AppError> {
        let target = self.root_dir.join(path);
        
        if target.to_string_lossy().contains("..") {
            return Err(AppError::Validation("Path traversal detectado".into()));
        }

        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).await?;
        }

        fs::write(&target, content).await.map_err(AppError::System)
    }

    pub async fn list_files(&self, path: &str) -> Result<Vec<String>, AppError> {
        let safe_path = self.validate_path(path)?;
        
        let mut entries = Vec::new();
        let mut dir = fs::read_dir(safe_path).await?;
        
        while let Some(entry) = dir.next_entry().await? {
            let path = entry.path();
            let relative = path.strip_prefix(&self.root_dir)
                .map_err(|_| AppError::Logic("Erro ao calcular caminho relativo".into()))?;
            
            entries.push(relative.to_string_lossy().to_string());
        }
        
        Ok(entries)
    }

    pub async fn run_command(&self, cmd: &str, args: Vec<String>) -> Result<String, AppError> {
        if !self.allowed_commands.contains(&cmd.to_string()) {
            return Err(AppError::Validation(format!("Comando não permitido: {}", cmd)));
        }

        let output = Command::new(cmd)
            .args(&args)
            .current_dir(&self.root_dir)
            .output()
            .await
            .map_err(AppError::System)?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        let result = if output.status.success() {
            json!({
                "success": true,
                "stdout": stdout,
                "stderr": stderr
            })
        } else {
            json!({
                "success": false,
                "stdout": stdout,
                "stderr": stderr,
                "exit_code": output.status.code()
            })
        };

        Ok(serde_json::to_string(&result)?)
    }

    pub fn get_root(&self) -> &Path {
        &self.root_dir
    }

    /// Verifica se um comando é permitido
    pub fn is_command_allowed(&self, cmd: &str) -> bool {
        self.allowed_commands.contains(&cmd.to_string())
    }
}

