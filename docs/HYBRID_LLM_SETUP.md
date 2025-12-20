# 🧠 Sistema Híbrido de LLMs - Ricardo

O Ricardo agora usa um **sistema inteligente de roteamento** que escolhe o melhor modelo para cada tarefa.

## 🎯 Arquitetura

```
┌─────────────────────────────────────────┐
│         Ricardo Brain                     │
│  ┌───────────────────────────────────┐   │
│  │  LLM Router (Smart Router)        │   │
│  │                                    │   │
│  │  Chat → Anthropic Sonnet 4.5      │   │
│  │  Planejamento → Anthropic Opus 4.5 │   │
│  │  Execução → Ollama (smart-proxy)   │   │
│  └───────────────────────────────────┘   │
└─────────────────────────────────────────┘
```

## 🔄 Fluxo de Decisão

### 1. Detecção de Tarefa

O router analisa a mensagem e detecta o tipo:

- **Chat**: Conversa natural, perguntas simples
- **Planejamento**: Estratégia, arquitetura, análise complexa
- **Execução**: Comandos, código, ações diretas

### 2. Roteamento

```rust
match task_type {
    TaskType::Chat => Anthropic Sonnet 4.5
    TaskType::Planning => Anthropic Opus 4.5
    TaskType::Execution => Ollama (via smart-proxy)
}
```

### 3. Smart Proxy (Ollama)

O smart-proxy escolhe automaticamente o melhor modelo local:

- `qwen2:0.5b` → Ultra-rápido (classificação)
- `phi3:mini` → Rápido (summarization)
- `mistral:instruct` → Médio (conversação)
- `mistral:7b-instruct` → Médio (código)
- `llama3.1:8b` → Médio (raciocínio)
- `gemma2:9b` → Lento (raciocínio complexo)

## ⚙️ Configuração

### Variáveis de Ambiente

```env
# Anthropic (Chat e Planejamento)
APP_ANTHROPIC__API_KEY=sk-ant-api03-...
APP_ANTHROPIC__CHAT_MODEL=claude-3-5-sonnet-20241022
APP_ANTHROPIC__PLANNING_MODEL=claude-3-opus-20240229

# Ollama (Execução)
APP_OLLAMA__URL=http://localhost:11434
APP_OLLAMA__PROXY_URL=http://localhost:11435
```

### Requisitos

1. **Anthropic API Key**: No `.env` (já configurado)
2. **Ollama rodando**: Porta 11434
3. **Smart Proxy rodando**: Porta 11435

## 🎨 Exemplos de Uso

### Chat (Sonnet 4.5)
```
Usuário: "Como está o projeto?"
→ Router detecta: Chat
→ Usa: Anthropic Sonnet 4.5
→ Resposta: Conversacional e natural
```

### Planejamento (Opus 4.5)
```
Usuário: "Qual a melhor arquitetura para este sistema?"
→ Router detecta: Planning
→ Usa: Anthropic Opus 4.5
→ Resposta: Análise profunda, estratégia detalhada
```

### Execução (Ollama)
```
Usuário: "Execute cargo check"
→ Router detecta: Execution
→ Usa: Ollama via smart-proxy
→ Smart-proxy escolhe: mistral:7b-instruct (melhor para código)
→ Executa comando localmente
```

## 🔍 Detecção de Tarefa

### Palavras-chave de Planejamento
- "planejar", "estratégia", "arquitetura", "design"
- "como fazer", "melhor abordagem", "sugira"
- "analise", "avalie", "compare", "refatore"

### Palavras-chave de Execução
- "execute", "rode", "faça", "crie", "adicione"
- "escreva", "implemente", "compile", "teste"

### Default: Chat
- Tudo que não é planejamento ou execução

## 💰 Benefícios

1. **Custo Otimizado**: 
   - Sonnet para chat (mais barato)
   - Opus só para planejamento complexo
   - Ollama local para execução (grátis)

2. **Performance**:
   - Execuções rápidas via Ollama local
   - Planejamento profundo com Opus
   - Chat natural com Sonnet

3. **Privacidade**:
   - Código/comandos não saem do Mac (Ollama)
   - Conversas podem usar Anthropic (opcional)

## 🚀 Testando

1. **Verificar Ollama**:
   ```bash
   curl http://localhost:11434/api/tags
   ```

2. **Verificar Smart Proxy**:
   ```bash
   curl http://localhost:11435/api/tags
   ```

3. **Testar Chat**:
   ```
   "Olá, como você está?"
   → Deve usar Sonnet 4.5
   ```

4. **Testar Planejamento**:
   ```
   "Qual a melhor estratégia para refatorar este código?"
   → Deve usar Opus 4.5
   ```

5. **Testar Execução**:
   ```
   "Execute cargo check no projeto"
   → Deve usar Ollama (smart-proxy escolhe modelo)
   ```

## 📊 Logs

O sistema registra qual modelo foi usado:

```json
{
  "event_type": "MESSAGE_SENT",
  "payload": {
    "text": "...",
    "task_type": "Chat" | "Planning" | "Execution"
  }
}
```

## 🔧 Troubleshooting

### Anthropic não responde
- Verifique `APP_ANTHROPIC__API_KEY` no `.env`
- Verifique se a chave está válida
- Verifique limites de rate

### Ollama não responde
- Verifique se Ollama está rodando: `ollama serve`
- Verifique porta 11434
- Verifique se smart-proxy está rodando na 11435

### Smart Proxy não escolhe modelo
- Verifique logs do smart-proxy
- Verifique se modelos estão disponíveis: `ollama list`

