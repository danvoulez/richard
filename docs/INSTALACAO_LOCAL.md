# 🚀 Instalação Local - Backend e PWA

## 📋 Pré-requisitos

- ✅ Rust toolchain (cargo 1.88.0)
- ✅ PostgreSQL 14.19
- ✅ pnpm 10.20.0
- ✅ Python 3 (para gerar chaves)

---

## 🔧 Passo 1: Configurar Banco de Dados

### 1.1 Criar banco de dados

```bash
# Conectar ao PostgreSQL
psql postgres

# Criar banco de dados
CREATE DATABASE ricardo_ledger;

# Sair
\q
```

### 1.2 Executar schema

```bash
cd /Users/voulezvous/ProjetoVOX
psql -d ricardo_ledger -f db/schema.sql
```

---

## 🔑 Passo 2: Configurar Variáveis de Ambiente

### 2.1 Gerar chaves do agente

```bash
cd /Users/voulezvous/ProjetoVOX
python3 scripts/generate_key.py
```

**Output esperado**:
```
Chave (hex): 4bad8050d488679843fdb007c7754b6e6f875a2ae5708f92c34c7ff39d2c70be
```

### 2.2 Configurar .env

Edite `.env` com as seguintes variáveis:

```env
# Server
APP_SERVER__PORT=3000
APP_SERVER__HOST=0.0.0.0

# Database (ajuste user/password conforme seu PostgreSQL)
APP_DATABASE__URL=postgresql://postgres:postgres@localhost:5432/ricardo_ledger
APP_DATABASE__MAX_CONNECTIONS=10

# Anthropic (já configurado no .env)
APP_ANTHROPIC__API_KEY=sk-ant-api03-your-anthropic-key-here
APP_ANTHROPIC__CHAT_MODEL=claude-3-5-sonnet-20241022
APP_ANTHROPIC__PLANNING_MODEL=claude-3-opus-20240229

# Ollama
APP_OLLAMA__URL=http://localhost:11434
APP_OLLAMA__PROXY_URL=http://localhost:11435

# Ricardo Agent (use as chaves geradas)
APP_RICARDO__AGENT_ID=550e8400-e29b-41d4-a716-446655440000
APP_RICARDO__PRIVATE_KEY_HEX=your-ed25519-private-key-hex-here-64-chars
APP_RICARDO__WORKSPACE_ROOT=./workspace
APP_RICARDO__MAX_FILE_SIZE=1048576
APP_RICARDO__ALLOWED_COMMANDS=cargo,git,ls,cat,echo,find,grep

# Logging
RUST_LOG=ricardo_engine=debug,tower_http=debug
```

---

## 🦀 Passo 3: Instalar e Compilar Backend

### 3.1 Instalar dependências

```bash
cd /Users/voulezvous/ProjetoVOX
cargo build --release
```

### 3.2 Criar workspace

```bash
mkdir -p workspace
```

### 3.3 Testar compilação

```bash
cargo check
```

---

## 📱 Passo 4: Instalar PWA

### 4.1 Instalar dependências

```bash
cd /Users/voulezvous/ProjetoVOX/ricardoagentpwa
pnpm install
```

### 4.2 Configurar .env do PWA

Crie `ricardoagentpwa/.env`:

```env
VITE_API_URL=http://localhost:3000
VITE_WS_URL=ws://localhost:3000
```

---

## 🚀 Passo 5: Executar

### Terminal 1: Backend

```bash
cd /Users/voulezvous/ProjetoVOX
cargo run --release
```

**Esperado**: 
```
🚀 Ricardo Engine ouvindo em 0.0.0.0:3000
```

### Terminal 2: PWA

```bash
cd /Users/voulezvous/ProjetoVOX/ricardoagentpwa
pnpm dev
```

**Esperado**:
```
VITE v6.x.x  ready in xxx ms

➜  Local:   http://localhost:5173/
```

---

## ✅ Verificação

### 1. Health Check

```bash
curl http://localhost:3000/health
```

**Esperado**: `Ricardo System: ONLINE`

### 2. Abrir PWA

Abrir no navegador: `http://localhost:5173`

**Esperado**: 
- PWA carrega
- Status mostra "PC Conectado"
- É possível criar projeto

---

## 🐛 Troubleshooting

### Erro: Database connection failed
- Verificar se PostgreSQL está rodando: `pg_isready`
- Verificar credenciais no `.env`
- Verificar se banco existe: `psql -l | grep ricardo_ledger`

### Erro: Port 3000 already in use
- Matar processo: `lsof -ti:3000 | xargs kill -9`
- Ou mudar porta no `.env`: `APP_SERVER__PORT=3001`

### Erro: Ollama not found
- Verificar se Ollama está rodando: `curl http://localhost:11435/api/tags`
- Se não estiver, pode continuar (Ollama é opcional para execução)

### Erro: Cargo build fails
- Atualizar Rust: `rustup update`
- Limpar cache: `cargo clean && cargo build`

---

## 📝 Notas

- Backend roda em `http://localhost:3000`
- PWA roda em `http://localhost:5173`
- Workspace padrão: `./workspace` (criado automaticamente)
- Logs do backend aparecem no terminal

---

**Pronto para usar!** 🎉

