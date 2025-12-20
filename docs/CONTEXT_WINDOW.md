# 🧠 Context Window Otimizado do Ricardo

O Ricardo agora usa um **sistema inteligente de gerenciamento de contexto** que otimiza o uso de tokens e mantém a memória relevante.

## ✨ Features

### 1. Estimativa de Tokens
- Aproximação: 1 token ≈ 4 caracteres
- Monitora uso de tokens em tempo real
- Respeita limites do modelo (ex: GPT-4 Turbo ~128k tokens)

### 2. Seleção Inteligente de Eventos
- **Prioridade 1**: Últimos 20 eventos (conversa recente)
- **Prioridade 2**: Eventos importantes (CODE_CHANGED, ERROR, HANDOVER)
- **Prioridade 3**: Eventos mais antigos se houver espaço

### 3. Handover como Base
- Se existe handover, usa como resumo de contexto antigo
- Economiza tokens ao resumir eventos antigos
- Mantém continuidade entre sessões

### 4. Summarization de Eventos
- Eventos são resumidos para economizar tokens
- Mensagens longas são truncadas (150 chars)
- Apenas informações essenciais são mantidas

## 🔧 Como Funciona

### Estrutura

```rust
ContextBuilder {
    max_tokens: 128000,        // Limite do modelo
    reserved_tokens: 2000,     // Para system prompt, tools, etc
}

ContextWindow {
    conversation_history: Vec<(role, content)>,  // Histórico de mensagens
    selected_events: Vec<UblEvent>,              // Eventos selecionados
    last_handover: Option<UblEvent>,             // Resumo anterior
    estimated_tokens: usize,                     // Tokens usados
}
```

### Fluxo de Construção

1. **Buscar eventos** do UBL (até `context_limit * 2` para ter opções)
2. **Buscar handover** mais recente (se existir)
3. **Construir ContextWindow**:
   - Incluir handover (resumo de contexto antigo)
   - Selecionar eventos recentes e importantes
   - Construir histórico de conversa
   - Estimar tokens usados
4. **Construir prompt** otimizado
5. **Enviar para LLM** respeitando limites

### Estratégia de Seleção

```rust
// 1. Handover (se disponível) - ~25% do espaço
if handover_exists {
    include_handover(); // Resumo de contexto antigo
}

// 2. Histórico de conversa - prioridade máxima
for event in recent_events {
    if is_message(event) && fits_in_budget() {
        include_in_conversation_history();
    }
}

// 3. Timeline de eventos importantes
for event in all_events {
    if is_important(event) && fits_in_budget() {
        include_in_timeline();
    }
}
```

## 📊 Otimizações

### 1. Summarization
Eventos são resumidos antes de incluir no contexto:

- **MESSAGE_SENT**: Primeiros 150 caracteres
- **CODE_CHANGED**: Apenas nome do arquivo
- **CODE_READ**: Apenas nome do arquivo
- **CMD_EXECUTED**: Apenas comando (sem output completo)
- **ERROR**: Primeiros 100 caracteres da mensagem

### 2. Priorização
- Conversas recentes sempre incluídas
- Eventos importantes (mudanças de código, erros) sempre incluídos
- Eventos antigos apenas se houver espaço

### 3. Handover
- Se existe handover, usa como base de contexto
- Economiza tokens ao resumir eventos antigos
- Mantém continuidade entre sessões longas

## 🎯 Benefícios

1. **Eficiência**: Usa tokens de forma inteligente
2. **Memória**: Mantém contexto relevante
3. **Continuidade**: Handover conecta sessões
4. **Performance**: Respeita limites da API
5. **Qualidade**: Contexto focado e relevante

## 📈 Exemplo de Uso

### Antes (sem otimização)
```
- Busca últimos 50 eventos
- Inclui tudo no prompt
- Pode estourar limite de tokens
- Contexto desorganizado
```

### Depois (com otimização)
```
- Busca últimos 100 eventos (para ter opções)
- Seleciona ~20 eventos mais relevantes
- Inclui handover se disponível
- Respeita limite de tokens
- Contexto organizado e focado
```

## 🔍 Monitoramento

O `ContextWindow` expõe:
- `estimated_tokens`: Tokens estimados usados
- `conversation_history`: Histórico de mensagens
- `selected_events`: Eventos selecionados
- `last_handover`: Handover usado como base

## 🚀 Próximos Passos

- [ ] Token counting mais preciso (usar biblioteca)
- [ ] Cache de contextos frequentes
- [ ] Compressão de arquivos grandes
- [ ] Priorização baseada em relevância semântica
- [ ] Adaptive context window (ajusta tamanho dinamicamente)

