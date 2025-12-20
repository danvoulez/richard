# 🤖 Ricardo Agent PWA

Progressive Web App para interagir com o agente autônomo Ricardo.

## ✨ Features

- 💬 Chat em tempo real estilo WhatsApp
- 🔄 WebSocket para atualizações instantâneas
- 📊 Visualização de ações do agente (leitura/escrita de arquivos, comandos)
- 🎨 Interface moderna com dark mode
- 📱 PWA instalável (mobile e desktop)
- 🔍 Auditoria técnica com Gemini AI
- 📝 Histórico completo de eventos

## 🚀 Quick Start

### 1. Instalar Dependências

```bash
pnpm install
```

### 2. Configurar Variáveis de Ambiente

Copie `.env.example` para `.env`:

```bash
cp .env.example .env
```

Edite o `.env`:
```env
VITE_API_URL=http://localhost:3000
VITE_WS_URL=ws://localhost:3000
GEMINI_API_KEY=your-key-here  # Opcional, para auditoria
```

### 3. Iniciar Desenvolvimento

```bash
pnpm dev
```

O app estará disponível em `http://localhost:5173`

## 🏗️ Estrutura

```
ricardoagentpwa/
├── components/          # Componentes React
│   ├── chat/            # ChatBubble, ChatInput, MessageList
│   ├── actions/         # CommandLog, FilePreview
│   ├── layout/          # Header, Sidebar
│   └── ui/              # Componentes UI reutilizáveis
├── hooks/                # Hooks customizados
│   ├── useWebSocket.ts  # Hook para WebSocket
│   └── use-mobile.ts
├── stores/              # State management
│   └── chatStore.ts     # Store principal do chat
├── lib/                 # Utilitários e serviços
│   ├── api.ts           # Cliente API para backend Rust
│   └── utils.ts
├── types.ts             # TypeScript types
└── App.tsx              # Componente principal
```

## 🔌 Integração com Backend

O PWA se conecta ao backend Rust do Ricardo através de:

1. **REST API** (`lib/api.ts`)
   - `POST /api/chat` - Enviar mensagens
   - `GET /api/projects/:id/events` - Buscar eventos
   - `POST /api/projects/:id/handover` - Gerar handover

2. **WebSocket** (`hooks/useWebSocket.ts`)
   - `WS /ws` - Receber atualizações em tempo real

Veja `INTEGRATION_GUIDE.md` para detalhes completos.

## 📦 Scripts

```bash
pnpm dev      # Desenvolvimento
pnpm build    # Build para produção
pnpm preview  # Preview do build
```

## 🎨 Customização

### Cores (Tailwind)

As cores estão definidas em `styles/globals.css`:

- `--wa-bg`: Cor de fundo
- `--wa-primary`: Cor primária (verde WhatsApp)
- `--wa-accent`: Cor de destaque
- `--wa-text`: Cor do texto

### Tema Dark

O dark mode é controlado pelo store e aplicado automaticamente via classe `dark` no body.

## 🔒 Segurança

- User ID gerado automaticamente (UUID)
- Comunicação via HTTPS em produção
- Validação de inputs no frontend
- Sanitização de mensagens antes de exibir

## 📱 PWA

O app é um PWA completo:

- **Manifest**: `manifest.json`
- **Service Worker**: `sw.js`
- **Instalável**: Banner automático em dispositivos compatíveis
- **Offline**: Cache de assets (em desenvolvimento)

## 🐛 Troubleshooting

### Backend não conecta
- Verifique se o servidor Rust está rodando
- Verifique `VITE_API_URL` no `.env`
- Verifique CORS no backend

### WebSocket não conecta
- Verifique `VITE_WS_URL` no `.env`
- Verifique firewall/proxy
- Verifique console do navegador

### Ações não aparecem
- Verifique se eventos estão sendo salvos no UBL
- Verifique console para erros
- Verifique `extractActionsFromEvents()` em `lib/api.ts`

## 📚 Documentação

- [Guia de Integração](./INTEGRATION_GUIDE.md) - Como o PWA se conecta ao backend
- [Frontend Prompt](../FRONTEND_PROMPT.md) - Especificação completa do PWA

## 🚧 Roadmap

- [ ] Autenticação real (JWT)
- [ ] Fila de mensagens offline
- [ ] Notificações push
- [ ] Melhor tratamento de erros
- [ ] Retry automático
- [ ] Paginação de eventos
- [ ] Export de conversas
- [ ] Busca no histórico

## 📄 Licença

MIT

