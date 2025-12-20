use serde::Deserialize;
use config::{Config, ConfigError, Environment, File};
use std::env;

#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub openai: OpenAiConfig,
    pub anthropic: AnthropicConfig,
    pub ollama: OllamaConfig,
    pub ricardo: RicardoConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub port: u16,
    pub host: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct OpenAiConfig {
    pub api_key: String,
    pub model: String,
    #[serde(default = "default_context_limit")]
    pub context_limit: i64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AnthropicConfig {
    pub api_key: String,
    #[serde(default = "default_sonnet_model")]
    pub chat_model: String,
    #[serde(default = "default_opus_model")]
    pub planning_model: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct OllamaConfig {
    #[serde(default = "default_ollama_url")]
    pub url: String,
    #[serde(default = "default_ollama_proxy_url")]
    pub proxy_url: String,
}

fn default_sonnet_model() -> String {
    "claude-3-5-sonnet-20241022".to_string() // Claude Sonnet 4.5 (latest)
}

fn default_opus_model() -> String {
    "claude-3-opus-20240229".to_string() // Claude Opus 4.5 (latest)
}

fn default_ollama_url() -> String {
    "http://localhost:11434".to_string()
}

fn default_ollama_proxy_url() -> String {
    "http://localhost:11435".to_string()
}

#[derive(Debug, Deserialize, Clone)]
pub struct RicardoConfig {
    pub agent_id: String,
    pub private_key_hex: String,
    pub workspace_root: String,
    #[serde(default = "default_max_file_size")]
    pub max_file_size: usize,
    #[serde(default = "default_allowed_commands")]
    pub allowed_commands: Vec<String>,
}

fn default_context_limit() -> i64 {
    50
}

fn default_max_file_size() -> usize {
    1024 * 1024 // 1MB
}

fn default_allowed_commands() -> Vec<String> {
    vec![
        "cargo".to_string(),
        "git".to_string(),
        "ls".to_string(),
        "cat".to_string(),
        "echo".to_string(),
        "find".to_string(),
        "grep".to_string(),
    ]
}

impl Settings {
    pub fn new() -> Result<Self, ConfigError> {
        let s = Config::builder()
            .set_default("server.port", 3000)?
            .set_default("server.host", "0.0.0.0")?
            .set_default("openai.model", "gpt-4-turbo-preview")?
            .set_default("openai.context_limit", 50)?
            .set_default("anthropic.chat_model", "claude-3-5-sonnet-20241022")?
            .set_default("anthropic.planning_model", "claude-3-opus-20240229")?
            .set_default("ollama.url", "http://localhost:11434")?
            .set_default("ollama.proxy_url", "http://localhost:11435")?
            .set_default("database.max_connections", 10)?
            .set_default("ricardo.max_file_size", 1048576)?
            .add_source(File::with_name("config/default").required(false))
            .add_source(Environment::with_prefix("APP").separator("__"))
            .build()?;

        s.try_deserialize()
    }
}

