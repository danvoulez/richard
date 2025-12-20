# Ricardo Engine - Agente Autônomo Auditável

Sistema de agente autônomo construído em Rust que opera dentro do framework LogLine, garantindo imutabilidade e auditabilidade completa de todas as ações.

## 🏗️ Arquitetura

- **Backend**: Rust (Axum + Tokio)
- **Database**: PostgreSQL (Railway) com schema Append-Only
- **AI**: OpenAI GPT-4 com Function Calling
- **Real-time**: WebSocket para atualizações em tempo real
- **Segurança**: Sandbox de arquivos, validação de comandos, criptografia Ed25519

## 🚀 Quick Start

### 1. Configuração do Banco de Dados

Execute o schema SQL no seu banco PostgreSQL:

```bash
psql -U postgres -d ricardo_ledger -f db/schema.sql
```

### 2. Configuração do Ambiente

Copie o arquivo de exemplo e configure:

```bash
cp .env.example .env
```

Edite o `.env` com suas credenciais:
- `APP_DATABASE__URL`: URL de conexão do PostgreSQL
- `APP_OPENAI__API_KEY`: Sua chave da OpenAI
- `APP_RICARDO__PRIVATE_KEY_HEX`: Chave privada Ed25519 (64 caracteres hex)

### 3. Gerar Chave Ed25519

```bash
# Usando Python
python3 -c "from cryptography.hazmat.primitives.asymmetric import ed25519; import secrets; key = ed25519.Ed25519PrivateKey.generate(); print(key.private_bytes_raw().hex())"
```

### 4. Build e Execução

```bash
# Build em modo release (recomendado)
cargo build --release

# Executar
cargo run --release
```

O servidor estará disponível em `http://localhost:3000`

## 📡 API Endpoints

### POST `/api/chat`
Envia uma mensagem para o agente Ricardo.

**Request:**
```json
{
  "project_id": "meu-projeto",
  "user_id": "550e8400-e29b-41d4-a716-446655440000",
  "message": "Adicione uma função de validação no arquivo main.rs"
}
```

**Response:**
```json
{
  "status": "success",
  "reply": "Função adicionada com sucesso. Executei cargo check e não há erros."
}
```

### GET `/api/projects/:project_id/events`
Recupera o histórico de eventos de um projeto.

### POST `/api/projects/:project_id/handover`
Gera um resumo de handover para a próxima sessão.

### WebSocket `/ws`
Conexão WebSocket para receber atualizações em tempo real.

## 🛠️ Ferramentas Disponíveis

O Ricardo pode usar as seguintes ferramentas via Function Calling:

1. **read_file**: Lê o conteúdo de um arquivo
2. **write_file**: Escreve ou modifica um arquivo
3. **list_files**: Lista arquivos em um diretório
4. **run_command**: Executa comandos permitidos (cargo, git, etc)

## 🔒 Segurança

- **Sandbox**: Todos os acessos a arquivos são validados para não sair do workspace
- **Whitelist de Comandos**: Apenas comandos permitidos podem ser executados
- **Path Traversal Protection**: Bloqueio de tentativas de acessar arquivos fora do workspace
- **Imutabilidade**: O UBL é Append-Only, nenhum evento pode ser deletado ou modificado

## 📊 Universal Business Ledger (UBL)

Cada ação do Ricardo é registrada no UBL com:
- Hash Blake3 do evento anterior (cadeia imutável)
- Assinatura Ed25519 do agente
- Payload JSONB com detalhes da ação
- Timestamp preciso

## 🧠 Componentes Principais

- **RicardoBrain**: Orquestra a interação com a LLM e execução de ferramentas
- **LedgerService**: Gerencia o UBL (escrita e leitura de eventos)
- **Narrator**: Constrói contexto narrativo rico para a LLM
- **AffordanceManager**: Valida ações antes de executar
- **HandoverWriter**: Gera resumos de sessão

## 📝 Documentação

Documentação completa disponível na pasta [`docs/`](./docs/):
- [Arquitetura](./docs/ARCHITECTURE.md) - Visão geral da arquitetura do sistema
- [Instalação Local](./docs/INSTALACAO_LOCAL.md) - Guia de instalação
- [Setup LLM Híbrido](./docs/HYBRID_LLM_SETUP.md) - Configuração de múltiplos modelos LLM
- [Context Window](./docs/CONTEXT_WINDOW.md) - Gerenciamento de contexto
- E mais documentação técnica na pasta `docs/`

## 📝 Notas de Desenvolvimento

- O código usa `async-openai` com suporte a Function Calling real
- WebSocket implementado com `axum` e `futures-util`
- Validação robusta de paths e comandos
- Tratamento de erros com `thiserror` e `anyhow`

## 🐛 Troubleshooting

**Erro de conexão com banco:**
- Verifique a URL no `.env`
- Certifique-se de que o schema foi executado

**Erro de chave privada:**
- A chave deve ter exatamente 64 caracteres hex
- Use o script Python acima para gerar uma nova

**Comandos não executam:**
- Verifique a whitelist em `APP_RICARDO__ALLOWED_COMMANDS`
- Comandos perigosos são bloqueados automaticamente

