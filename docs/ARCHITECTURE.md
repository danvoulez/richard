# 🏗️ Arquitetura do Ricardo - Sistema Completo

## 📐 Visão Geral

```
┌─────────────────────────────────────────────────────────────┐
│                    SEU MAC (Local)                          │
│                                                               │
│  ┌──────────────────────────────────────────────────────┐   │
│  │  PWA "WhatsApp" (ricardoagentpwa)                    │   │
│  │  - React 18 + TypeScript                              │   │
│  │  - Vite + Tailwind CSS                                │   │
│  │  - WebSocket para tempo real                          │   │
│  │  - PWA instalável (offline support)                  │   │
│  │  - Interface tipo WhatsApp                            │   │
│  └──────────────────┬───────────────────────────────────┘   │
│                     │ HTTP/WebSocket                          │
│                     ▼                                          │
│  ┌──────────────────────────────────────────────────────┐   │
│  │  Backend Rust (ricardo_engine)                       │   │
│  │  - Axum Web Server (porta 3000)                      │   │
│  │  - PostgreSQL (UBL - Universal Business Ledger)     │   │
│  │  - WebSocket Server                                  │   │
│  │                                                       │   │
│  │  ┌──────────────────────────────────────────────┐   │   │
│  │  │  RicardoBrain (Agente Autônomo)              │   │   │
│  │  │  - LLM Router (Anthropic + Ollama)            │   │   │
│  │  │  - Context Management                          │   │   │
│  │  │  - Tool Execution                             │   │   │
│  │  └──────────────────┬─────────────────────────────┘   │   │
│  │                     │                                   │   │
│  │  ┌──────────────────▼─────────────────────────────┐   │   │
│  │  │  Sandbox (Workspace Seguro)                     │   │   │
│  │  │  - Path validation                              │   │   │
│  │  │  - Command whitelist                            │   │   │
│  │  │  - File size limits                             │   │   │
│  │  │  - Git support ✅                               │   │   │
│  │  └──────────────────┬─────────────────────────────┘   │   │
│  │                     │                                   │   │
│  │  ┌──────────────────▼─────────────────────────────┐   │   │
│  │  │  RicardoTerminal (Terminal Interativo)         │   │   │
│  │  │  - Working directory persistente               │   │   │
│  │  │  - Command history                             │   │   │
│  │  │  - Real-time output streaming                  │   │   │
│  │  └────────────────────────────────────────────────┘   │   │
│  └──────────────────────────────────────────────────────┘   │
│                                                               │
│  ┌──────────────────────────────────────────────────────┐   │
│  │  PostgreSQL (Local ou Remoto)                       │   │
│  │  - Universal Business Ledger (UBL)                  │   │
│  │  - Append-only schema                                │   │
│  │  - Blake3 hashing + Ed25519 signatures              │   │
│  └──────────────────────────────────────────────────────┘   │
│                                                               │
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│              Serviços Externos (Cloud)                      │
│                                                               │
│  ┌──────────────────┐  ┌──────────────────┐              │
│  │  Anthropic API   │  │  Ollama Smart     │              │
│  │  - Sonnet 4.5    │  │  Proxy (Local)    │              │
│  │  - Opus 4.5      │  │  - Modelos locais │              │
│  └──────────────────┘  └──────────────────┘              │
└─────────────────────────────────────────────────────────────┘
```

## 🛠️ Ferramentas Disponíveis (Tools)

O Ricardo tem **5 ferramentas principais** que ele pode usar via Function Calling:

### 1. **read_file**
- **Descrição**: Lê o conteúdo de um arquivo do projeto
- **Parâmetros**: `path` (string)
- **Validação**: Path traversal protection, file size limits

### 2. **write_file**
- **Descrição**: Escreve ou modifica um arquivo do projeto
- **Parâmetros**: `path` (string), `content` (string)
- **Validação**: Bloqueia arquivos críticos (.git/config, Cargo.lock, target/)

### 3. **list_files**
- **Descrição**: Lista arquivos em um diretório
- **Parâmetros**: `path` (string, opcional)
- **Validação**: Apenas listagem, sempre permitido

### 4. **run_command**
- **Descrição**: Executa comandos no terminal interativo
- **Parâmetros**: `command` (string)
- **Comandos Permitidos**: 
  - ✅ `cargo` (build, check, test, run, etc)
  - ✅ `git` (status, add, commit, push, pull, etc)
  - ✅ `ls`, `cat`, `echo`, `find`, `grep`
- **Features**:
  - Working directory persistente
  - Command history
  - Real-time output streaming
  - Auto-registro no UBL

### 5. **change_directory**
- **Descrição**: Muda o working directory do terminal
- **Parâmetros**: `path` (string)
- **Validação**: Path traversal protection

## 🔒 Segurança do Sandbox

### Path Validation
- ✅ Bloqueio de `..` (path traversal)
- ✅ Validação de caminhos absolutos
- ✅ Restrição ao workspace root

### Command Whitelist
```rust
allowed_commands: [
    "cargo",  // Rust toolchain
    "git",    // Version control ✅
    "ls",     // List files
    "cat",    // Read files
    "echo",   // Echo text
    "find",   // Find files
    "grep",   // Search text
]
```

### Command Blacklist
- ❌ `rm`, `rmdir`, `del` (deletar arquivos)
- ❌ `format`, `mkfs` (formatação)
- ❌ `dd`, `shutdown`, `reboot` (sistema)
- ❌ `sudo` (elevação de privilégios)

### File Protection
- ❌ `.git/config` (não pode modificar)
- ❌ `Cargo.lock` (gerado automaticamente)
- ❌ `target/` (build artifacts)

## 📱 PWA Frontend

### Tecnologias
- **React 18** com TypeScript
- **Vite** (build tool)
- **Tailwind CSS** (styling)
- **Zustand** (state management)
- **WebSocket API** (real-time)
- **Workbox** (PWA service worker)

### Features
- ✅ Interface tipo WhatsApp
- ✅ Chat em tempo real
- ✅ Preview de arquivos
- ✅ Log de comandos
- ✅ Instalável como PWA
- ✅ Funciona offline (com cache)

## 🧠 LLM Router (Sistema Híbrido)

### Detecção Automática de Tarefa
- **Chat** → Anthropic Sonnet 4.5
- **Planejamento** → Anthropic Opus 4.5
- **Execução** → Ollama (smart-proxy local)

### Modelos
- **Sonnet 4.5**: Conversação natural, rápido
- **Opus 4.5**: Reasoning profundo, planejamento complexo
- **Ollama**: Execução local, privacidade

## 📊 Universal Business Ledger (UBL)

### Características
- ✅ **Append-only**: Nenhum evento pode ser deletado
- ✅ **Imutável**: Hash Blake3 de cada evento
- ✅ **Auditável**: Assinatura Ed25519 do agente
- ✅ **Rastreável**: Cadeia de eventos linkada

### Eventos Registrados
- Mensagens (user e agent)
- Leitura de arquivos
- Modificação de arquivos
- Execução de comandos
- Mudanças de diretório

## 🚀 Como Rodar

### Backend (Rust)
```bash
# 1. Configurar .env
cp .env.example .env
# Editar com suas chaves API

# 2. Rodar migrations
sqlx migrate run

# 3. Iniciar servidor
cargo run
# → http://localhost:3000
```

### Frontend (PWA)
```bash
cd ricardoagentpwa
pnpm install
pnpm dev
# → http://localhost:5173
```

## 📦 Dependências Principais

### Backend
- `axum` - Web framework
- `tokio` - Async runtime
- `sqlx` - Database
- `reqwest` - HTTP client
- `blake3` - Hashing
- `ed25519-dalek` - Cryptography

### Frontend
- `react` - UI framework
- `vite` - Build tool
- `tailwindcss` - Styling
- `zustand` - State
- `workbox` - PWA

## ✅ Checklist de Funcionalidades

- [x] Backend Rust rodando localmente
- [x] Sandbox com validação de paths
- [x] Git support (via run_command)
- [x] 5 ferramentas principais
- [x] Terminal interativo com estado
- [x] PWA frontend tipo WhatsApp
- [x] WebSocket para tempo real
- [x] UBL para auditoria
- [x] LLM Router híbrido
- [x] Anthropic API integrada
- [x] Ollama local integrado

---

**Status**: ✅ Sistema Completo e Funcional
**Localização**: Mac local (backend) + PWA (navegador)
**Arquitetura**: Backend Rust + Frontend React PWA

