# 🔌 Guia de Integração - PWA com Backend Rust

Este guia explica como o PWA se integra com o backend Rust do Ricardo.

## 📡 Endpoints Utilizados

### 1. Health Check
```
GET /health
```
Verifica se o servidor está online.

### 2. Chat
```
POST /api/chat
Body: {
  "project_id": "string",
  "user_id": "string (UUID)",
  "message": "string"
}

Response: {
  "status": "success",
  "reply": "string"
}
```

### 3. Eventos do Projeto
```
GET /api/projects/:project_id/events

Response: {
  "status": "success",
  "events": [
    {
      "sequence_id": 1,
      "project_id": "string",
      "actor_id": "uuid",
      "role": "USER" | "AGENT" | "SYSTEM",
      "event_type": "MESSAGE_SENT" | "CODE_READ" | "CODE_CHANGED" | "CMD_EXECUTED" | "HANDOVER" | "ERROR",
      "payload": {},
      "created_at": "ISO8601",
      "prev_hash": "string",
      "curr_hash": "string",
      "signature": "string"
    }
  ]
}
```

### 4. Handover
```
POST /api/projects/:project_id/handover

Response: {
  "status": "success",
  "handover": "markdown string"
}
```

### 5. WebSocket
```
WS /ws
```

Recebe atualizações em tempo real:
```json
{
  "type": "chat_response",
  "project_id": "string",
  "user_id": "string",
  "message": "string",
  "response": "string"
}
```

## 🔄 Fluxo de Integração

### Envio de Mensagem

1. **Usuário digita mensagem** → `ChatInput` component
2. **Store processa** → `processMessage()` em `chatStore.ts`
3. **API call** → `api.sendMessage()` → `POST /api/chat`
4. **Backend processa** → Ricardo executa ações e retorna resposta
5. **Frontend recebe** → Extrai ações dos eventos e exibe resposta

### Extração de Ações

O frontend busca eventos recentes após cada mensagem para extrair ações:

```typescript
const events = await api.getEvents(projectId);
const actions = extractActionsFromEvents(events.events);
```

As ações são mapeadas para o formato do frontend:
- `CODE_READ` → `ActionType.CODE_READ`
- `CODE_CHANGED` → `ActionType.CODE_CHANGED`
- `CMD_EXECUTED` → `ActionType.CMD_EXECUTED`
- `ERROR` → `ActionType.ERROR`

### WebSocket em Tempo Real

O WebSocket recebe atualizações quando o backend processa mensagens:

```typescript
useWebSocket(true, (message) => {
  if (message.type === 'chat_response') {
    // Adiciona mensagem do agente
    addMessage(message.project_id, {
      type: MessageType.AGENT,
      content: message.response,
      timestamp: new Date(),
    });
  }
});
```

## 🛠️ Configuração

### Variáveis de Ambiente

Crie um arquivo `.env`:

```env
VITE_API_URL=http://localhost:3000
VITE_WS_URL=ws://localhost:3000
```

### User ID

O frontend gera automaticamente um `user_id` UUID e salva no localStorage. 
Em produção, isso deveria vir de um sistema de autenticação.

## 📦 Estrutura de Dados

### Message (Frontend)
```typescript
interface Message {
  id: string;
  type: MessageType; // USER | AGENT | SYSTEM | ACTION
  content: string;
  timestamp: Date;
  status: 'sending' | 'delivered' | 'read';
  actions?: AgentAction[];
}
```

### AgentAction (Frontend)
```typescript
interface AgentAction {
  type: ActionType; // CODE_READ | CODE_CHANGED | CMD_EXECUTED | ERROR
  fileName?: string;
  command?: string;
  details?: string;
  timestamp: Date;
}
```

### UblEvent (Backend → Frontend)
```typescript
interface UblEvent {
  sequence_id: number;
  project_id: string;
  actor_id: string;
  role: string;
  event_type: string;
  payload: any; // JSONB do PostgreSQL
  created_at: string;
  prev_hash: string;
  curr_hash: string;
  signature: string;
}
```

## 🔍 Mapeamento de Eventos

| Backend Event Type | Frontend Action Type | Payload Fields |
|-------------------|---------------------|----------------|
| `CODE_READ` | `CODE_READ` | `payload.file_path` → `fileName` |
| `CODE_CHANGED` | `CODE_CHANGED` | `payload.file_path` → `fileName` |
| `CMD_EXECUTED` | `CMD_EXECUTED` | `payload.command` → `command` |
| `ERROR` | `ERROR` | `payload.error` → `details` |

## 🚀 Testando a Integração

1. **Inicie o backend Rust:**
   ```bash
   cd /Users/voulezvous/ProjetoVOX
   cargo run --release
   ```

2. **Inicie o PWA:**
   ```bash
   cd ricardoagentpwa
   pnpm dev
   ```

3. **Crie um projeto** no PWA

4. **Envie uma mensagem** como "Liste os arquivos do projeto"

5. **Verifique:**
   - Mensagem aparece no chat
   - Ricardo responde
   - Ações aparecem como badges
   - CommandLog mostra histórico

## 🐛 Troubleshooting

### Backend não conecta
- Verifique se o servidor Rust está rodando na porta 3000
- Verifique `VITE_API_URL` no `.env`

### WebSocket não conecta
- Verifique `VITE_WS_URL` no `.env`
- Verifique se o backend tem CORS habilitado
- Verifique o console do navegador para erros

### Ações não aparecem
- Verifique se os eventos estão sendo salvos no UBL
- Verifique o console para erros na extração de ações
- Verifique se `extractActionsFromEvents()` está funcionando

### Mensagens não chegam
- Verifique a resposta da API no Network tab
- Verifique se `user_id` está sendo enviado corretamente
- Verifique logs do backend Rust

## 📝 Próximos Passos

- [ ] Adicionar autenticação real (JWT)
- [ ] Implementar fila de mensagens offline
- [ ] Adicionar notificações push
- [ ] Melhorar tratamento de erros
- [ ] Adicionar retry automático
- [ ] Implementar paginação de eventos

