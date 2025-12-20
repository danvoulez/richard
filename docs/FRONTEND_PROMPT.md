# 🎨 Prompt Completo: PWA "WhatsApp" para Ricardo Agent

## 📋 Visão Geral

Construa um Progressive Web App (PWA) estilo WhatsApp para interagir com o agente autônomo Ricardo. O app deve permitir conversas em tempo real, visualização de histórico, e feedback visual de ações do agente (leitura/escrita de arquivos, execução de comandos).

---

## 🛠️ Stack Tecnológica

### Core
- **Framework**: React 18+ com TypeScript
- **Build Tool**: Vite
- **State Management**: Zustand ou React Context
- **Styling**: Tailwind CSS + Headless UI
- **Icons**: Heroicons ou Lucide React

### PWA
- **Service Worker**: Workbox (via Vite PWA plugin)
- **Manifest**: Configuração completa para instalação
- **Offline**: Cache de assets e fallback offline

### Comunicação
- **HTTP Client**: Axios ou Fetch API
- **WebSocket**: Native WebSocket API ou `@stomp/stompjs`
- **Real-time**: Conexão WebSocket persistente com reconexão automática

### UI/UX
- **Animações**: Framer Motion
- **Notificações**: Web Notifications API
- **Toasts**: Sonner ou react-hot-toast
- **Loading States**: Skeleton loaders

---

## 🎯 Funcionalidades Principais

### 1. Interface de Chat (Estilo WhatsApp)
- **Lista de Conversas**: Sidebar com projetos/conversas
- **Área de Mensagens**: Bubbles de chat (verde para usuário, cinza para Ricardo)
- **Input de Mensagem**: Campo de texto com suporte a markdown
- **Status de Entrega**: Indicadores visuais (enviando, entregue, lido)
- **Timestamps**: Horário formatado em cada mensagem

### 2. Visualização de Ações do Agente
- **Badges de Ação**: Indicadores quando Ricardo lê/escreve arquivos
- **Preview de Arquivos**: Modal com preview de arquivos modificados
- **Log de Comandos**: Painel lateral com histórico de comandos executados
- **Status de Compilação**: Indicador visual quando `cargo check` é executado

### 3. Histórico e Contexto
- **Timeline de Eventos**: Visualização cronológica de todos os eventos
- **Filtros**: Filtrar por tipo de evento (mensagem, código, comando)
- **Busca**: Buscar no histórico de conversas
- **Export**: Exportar conversa como markdown

### 4. Projetos e Workspace
- **Seletor de Projeto**: Dropdown para escolher projeto ativo
- **File Tree**: Árvore de arquivos do projeto (read-only)
- **Handover View**: Visualização do resumo de handover

### 5. PWA Features
- **Instalação**: Banner de "Adicionar à Tela Inicial"
- **Offline Mode**: Mensagem quando offline, fila de mensagens
- **Notificações**: Notificações push para novas respostas
- **Background Sync**: Sincronização quando volta online

---

## 📁 Estrutura de Arquivos

```
ricardo-pwa/
├── public/
│   ├── manifest.json
│   ├── icons/
│   │   ├── icon-192x192.png
│   │   ├── icon-512x512.png
│   │   └── apple-touch-icon.png
│   └── offline.html
├── src/
│   ├── components/
│   │   ├── chat/
│   │   │   ├── ChatBubble.tsx
│   │   │   ├── ChatInput.tsx
│   │   │   ├── MessageList.tsx
│   │   │   └── TypingIndicator.tsx
│   │   ├── actions/
│   │   │   ├── ActionBadge.tsx
│   │   │   ├── FilePreview.tsx
│   │   │   └── CommandLog.tsx
│   │   ├── layout/
│   │   │   ├── Sidebar.tsx
│   │   │   ├── Header.tsx
│   │   │   └── ProjectSelector.tsx
│   │   └── ui/
│   │       ├── Button.tsx
│   │       ├── Input.tsx
│   │       └── Modal.tsx
│   ├── hooks/
│   │   ├── useWebSocket.ts
│   │   ├── useChat.ts
│   │   ├── useProjects.ts
│   │   └── usePWA.ts
│   ├── services/
│   │   ├── api.ts
│   │   ├── websocket.ts
│   │   └── storage.ts
│   ├── stores/
│   │   ├── chatStore.ts
│   │   ├── projectStore.ts
│   │   └── uiStore.ts
│   ├── types/
│   │   ├── chat.ts
│   │   ├── events.ts
│   │   └── api.ts
│   ├── utils/
│   │   ├── format.ts
│   │   ├── markdown.ts
│   │   └── notifications.ts
│   ├── App.tsx
│   ├── main.tsx
│   └── vite-env.d.ts
├── package.json
├── vite.config.ts
├── tsconfig.json
└── tailwind.config.js
```

---

## 🎨 Design e UI

### Paleta de Cores (WhatsApp-inspired)
```css
--primary: #25D366 (verde WhatsApp)
--secondary: #128C7E
--background: #ECE5DD
--message-user: #DCF8C6
--message-agent: #FFFFFF
--text-primary: #303030
--text-secondary: #667781
--border: #E4E4E4
```

### Componentes Principais

#### ChatBubble
- **Usuário**: Bubbles verdes (`#DCF8C6`), alinhadas à direita
- **Ricardo**: Bubbles brancas, alinhadas à esquerda, com avatar
- **Sistema**: Bubbles cinzas centradas (eventos de sistema)
- **Markdown**: Renderização de código, links, listas
- **Timestamps**: Pequeno texto abaixo de cada mensagem

#### ActionBadge
- **Code Read**: Ícone de olho + nome do arquivo
- **Code Changed**: Ícone de edição + diff preview
- **Command**: Ícone de terminal + comando executado
- **Error**: Badge vermelho com mensagem de erro

#### FilePreview
- Modal com syntax highlighting
- Tabs para múltiplos arquivos
- Botão de copiar código
- Indicador de linha modificada

---

## 🔌 Integração com Backend

### API Endpoints

```typescript
// src/services/api.ts

const API_BASE = import.meta.env.VITE_API_URL || 'http://localhost:3000';

export const api = {
  // Enviar mensagem
  sendMessage: async (projectId: string, userId: string, message: string) => {
    const response = await fetch(`${API_BASE}/api/chat`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ project_id: projectId, user_id: userId, message }),
    });
    return response.json();
  },

  // Buscar eventos
  getEvents: async (projectId: string) => {
    const response = await fetch(`${API_BASE}/api/projects/${projectId}/events`);
    return response.json();
  },

  // Gerar handover
  generateHandover: async (projectId: string) => {
    const response = await fetch(`${API_BASE}/api/projects/${projectId}/handover`, {
      method: 'POST',
    });
    return response.json();
  },
};
```

### WebSocket Connection

```typescript
// src/hooks/useWebSocket.ts

export function useWebSocket(url: string) {
  const [socket, setSocket] = useState<WebSocket | null>(null);
  const [isConnected, setIsConnected] = useState(false);
  const [messages, setMessages] = useState<Message[]>([]);

  useEffect(() => {
    const ws = new WebSocket(url);
    
    ws.onopen = () => {
      setIsConnected(true);
      console.log('WebSocket connected');
    };

    ws.onmessage = (event) => {
      const data = JSON.parse(event.data);
      setMessages(prev => [...prev, data]);
    };

    ws.onerror = (error) => {
      console.error('WebSocket error:', error);
    };

    ws.onclose = () => {
      setIsConnected(false);
      // Reconexão automática após 3 segundos
      setTimeout(() => {
        setSocket(new WebSocket(url));
      }, 3000);
    };

    setSocket(ws);

    return () => {
      ws.close();
    };
  }, [url]);

  return { socket, isConnected, messages };
}
```

---

## 📱 PWA Configuration

### manifest.json
```json
{
  "name": "Ricardo Agent Chat",
  "short_name": "Ricardo",
  "description": "Chat com o agente autônomo Ricardo",
  "start_url": "/",
  "display": "standalone",
  "background_color": "#ECE5DD",
  "theme_color": "#25D366",
  "orientation": "portrait",
  "icons": [
    {
      "src": "/icons/icon-192x192.png",
      "sizes": "192x192",
      "type": "image/png",
      "purpose": "any maskable"
    },
    {
      "src": "/icons/icon-512x512.png",
      "sizes": "512x512",
      "type": "image/png",
      "purpose": "any maskable"
    }
  ]
}
```

### vite.config.ts (PWA Plugin)
```typescript
import { VitePWA } from 'vite-plugin-pwa';

export default defineConfig({
  plugins: [
    react(),
    VitePWA({
      registerType: 'autoUpdate',
      includeAssets: ['favicon.ico', 'apple-touch-icon.png'],
      manifest: {
        name: 'Ricardo Agent Chat',
        short_name: 'Ricardo',
        description: 'Chat com o agente autônomo Ricardo',
        theme_color: '#25D366',
        icons: [
          {
            src: 'pwa-192x192.png',
            sizes: '192x192',
            type: 'image/png'
          },
          {
            src: 'pwa-512x512.png',
            sizes: '512x512',
            type: 'image/png'
          }
        ]
      },
      workbox: {
        globPatterns: ['**/*.{js,css,html,ico,png,svg}'],
        runtimeCaching: [
          {
            urlPattern: /^https:\/\/api\./,
            handler: 'NetworkFirst',
            options: {
              cacheName: 'api-cache',
              expiration: {
                maxEntries: 50,
                maxAgeSeconds: 60 * 60 // 1 hora
              }
            }
          }
        ]
      }
    })
  ]
});
```

---

## 🎯 Features Detalhadas

### 1. Chat em Tempo Real

**Componente Principal:**
```typescript
// src/components/chat/ChatContainer.tsx

export function ChatContainer() {
  const { messages, sendMessage, isTyping } = useChat();
  const { isConnected } = useWebSocket('ws://localhost:3000/ws');
  const [input, setInput] = useState('');

  const handleSend = async () => {
    if (!input.trim()) return;
    
    await sendMessage(input);
    setInput('');
  };

  return (
    <div className="flex flex-col h-screen bg-[#ECE5DD]">
      <Header />
      <MessageList messages={messages} />
      {isTyping && <TypingIndicator />}
      <ChatInput 
        value={input}
        onChange={setInput}
        onSend={handleSend}
        disabled={!isConnected}
      />
    </div>
  );
}
```

**Características:**
- Auto-scroll para última mensagem
- Lazy loading de mensagens antigas
- Suporte a markdown (code blocks, links, bold)
- Copy-to-clipboard em blocos de código
- Timestamps relativos ("há 2 minutos")

### 2. Indicadores de Ação

**ActionBadge Component:**
```typescript
// src/components/actions/ActionBadge.tsx

export function ActionBadge({ event }: { event: UblEvent }) {
  const getIcon = () => {
    switch (event.event_type) {
      case 'CODE_READ':
        return <EyeIcon className="w-4 h-4" />;
      case 'CODE_CHANGED':
        return <PencilIcon className="w-4 h-4" />;
      case 'CMD_EXECUTED':
        return <TerminalIcon className="w-4 h-4" />;
      default:
        return null;
    }
  };

  return (
    <div className="flex items-center gap-2 px-3 py-1 bg-blue-100 rounded-full text-xs">
      {getIcon()}
      <span>{getActionText(event)}</span>
    </div>
  );
}
```

### 3. File Preview Modal

**Componente:**
```typescript
// src/components/actions/FilePreview.tsx

export function FilePreview({ filePath, content }: Props) {
  const [copied, setCopied] = useState(false);

  return (
    <Modal>
      <div className="p-4">
        <div className="flex justify-between items-center mb-2">
          <h3 className="font-mono text-sm">{filePath}</h3>
          <button onClick={copyToClipboard}>
            {copied ? 'Copiado!' : 'Copiar'}
          </button>
        </div>
        <SyntaxHighlighter language="rust" style={github}>
          {content}
        </SyntaxHighlighter>
      </div>
    </Modal>
  );
}
```

### 4. Command Log Sidebar

**Componente:**
```typescript
// src/components/actions/CommandLog.tsx

export function CommandLog() {
  const { events } = useEvents();
  const commands = events.filter(e => e.event_type === 'CMD_EXECUTED');

  return (
    <aside className="w-80 bg-white border-l">
      <h2 className="p-4 font-semibold">Comandos Executados</h2>
      <div className="overflow-y-auto">
        {commands.map(cmd => (
          <CommandItem key={cmd.sequence_id} command={cmd} />
        ))}
      </div>
    </aside>
  );
}
```

---

## 🔔 Notificações

### Web Notifications
```typescript
// src/utils/notifications.ts

export async function requestNotificationPermission() {
  if ('Notification' in window) {
    const permission = await Notification.requestPermission();
    return permission === 'granted';
  }
  return false;
}

export function showNotification(title: string, body: string) {
  if (Notification.permission === 'granted') {
    new Notification(title, {
      body,
      icon: '/icons/icon-192x192.png',
      badge: '/icons/icon-192x192.png',
    });
  }
}
```

---

## 📦 Dependências Principais

```json
{
  "dependencies": {
    "react": "^18.2.0",
    "react-dom": "^18.2.0",
    "react-router-dom": "^6.20.0",
    "zustand": "^4.4.7",
    "axios": "^1.6.2",
    "framer-motion": "^10.16.16",
    "react-markdown": "^9.0.1",
    "react-syntax-highlighter": "^15.5.0",
    "sonner": "^1.3.1",
    "lucide-react": "^0.294.0",
    "@headlessui/react": "^1.7.17"
  },
  "devDependencies": {
    "@types/react": "^18.2.43",
    "@types/react-dom": "^18.2.17",
    "@vitejs/plugin-react": "^4.2.1",
    "vite": "^5.0.8",
    "vite-plugin-pwa": "^0.17.4",
    "typescript": "^5.3.3",
    "tailwindcss": "^3.3.6",
    "autoprefixer": "^10.4.16",
    "postcss": "^8.4.32"
  }
}
```

---

## 🚀 Scripts de Build

```json
{
  "scripts": {
    "dev": "vite",
    "build": "tsc && vite build",
    "preview": "vite preview",
    "lint": "eslint . --ext ts,tsx --report-unused-disable-directives --max-warnings 0"
  }
}
```

---

## 🎨 Exemplo de Tela Principal

```
┌─────────────────────────────────────────────────────────┐
│  [☰] Ricardo Agent                    [📁 Projeto] [⚙️] │
├─────────────────────────────────────────────────────────┤
│                                                           │
│  ┌─────────────────────────────────────┐                 │
│  │ 🤖 Ricardo                          │                 │
│  │ Olá! Como posso ajudar hoje?        │                 │
│  │ 10:30                               │                 │
│  └─────────────────────────────────────┘                 │
│                                                           │
│                    ┌─────────────────────┐               │
│                    │ Adicione uma função │               │
│                    │ de validação        │               │
│                    │ 10:32 ✓✓            │               │
│                    └─────────────────────┘               │
│                                                           │
│  ┌─────────────────────────────────────┐                 │
│  │ 🤖 Ricardo                          │                 │
│  │ [📝] Lendo main.rs...               │                 │
│  │ [✏️] Modificando main.rs            │                 │
│  │ [⚙️] Executando cargo check         │                 │
│  │                                     │                 │
│  │ Função adicionada com sucesso!      │                 │
│  │ 10:33                               │                 │
│  └─────────────────────────────────────┘                 │
│                                                           │
│  ┌─────────────────────────────────────────────────────┐ │
│  │ Digite uma mensagem...                    [📤]      │ │
│  └─────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

---

## ✅ Checklist de Implementação

### Fase 1: Setup Base
- [ ] Criar projeto Vite + React + TypeScript
- [ ] Configurar Tailwind CSS
- [ ] Configurar PWA plugin
- [ ] Criar estrutura de pastas
- [ ] Configurar rotas básicas

### Fase 2: UI Core
- [ ] Implementar ChatBubble component
- [ ] Implementar ChatInput component
- [ ] Implementar MessageList com scroll
- [ ] Implementar Header e Sidebar
- [ ] Adicionar animações básicas

### Fase 3: Integração Backend
- [ ] Criar service de API
- [ ] Implementar WebSocket hook
- [ ] Integrar envio de mensagens
- [ ] Integrar recebimento de eventos
- [ ] Adicionar tratamento de erros

### Fase 4: Features Avançadas
- [ ] Implementar ActionBadge
- [ ] Implementar FilePreview modal
- [ ] Implementar CommandLog sidebar
- [ ] Adicionar busca no histórico
- [ ] Implementar export de conversa

### Fase 5: PWA
- [ ] Configurar Service Worker
- [ ] Implementar cache offline
- [ ] Adicionar notificações push
- [ ] Testar instalação em mobile
- [ ] Otimizar performance

### Fase 6: Polish
- [ ] Adicionar loading states
- [ ] Melhorar acessibilidade
- [ ] Adicionar dark mode (opcional)
- [ ] Testes E2E básicos
- [ ] Documentação

---

## 🎯 Resultado Esperado

Um PWA completo, instalável, que permite:
1. ✅ Conversar com Ricardo em tempo real
2. ✅ Ver ações do agente (leitura/escrita de arquivos)
3. ✅ Visualizar histórico completo
4. ✅ Funcionar offline (com fila de mensagens)
5. ✅ Receber notificações de novas respostas
6. ✅ Interface limpa e responsiva (mobile-first)

---

## 📝 Notas Finais

- **Performance**: Use React.memo para componentes pesados
- **Acessibilidade**: Adicione ARIA labels e suporte a teclado
- **Mobile**: Teste em dispositivos reais, não apenas em DevTools
- **Offline**: Implemente fila de mensagens para enviar quando voltar online
- **Segurança**: Valide inputs do usuário antes de enviar
- **Error Handling**: Trate todos os casos de erro (rede, API, WebSocket)

---

**Boa sorte com a implementação! 🚀**

