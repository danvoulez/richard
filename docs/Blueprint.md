Este é o Technical Engineering Blueprint para a construção do ecossistema "Ricardo". Ele foi desenhado para que um engenheiro de software possa implementar a infraestrutura completa, garantindo que o Agente opere como um Ator Econômico responsável dentro do framework LogLine.
🏗️ Engineering Specification: Project "Ricardo"
1. Stack Tecnológica e Infraestrutura
 * Ledger Central (Railway): PostgreSQL (Schema Append-Only) atuando como o Universal Business Ledger (UBL).
 * Agent Office (Mac Mini): Servidor local em Rust (Axum + Tokio).
 * Voz & Áudio: Google Assistant SDK (Input) + Google Cast Protocol (Output).
 * Frontend: React PWA com suporte a WebSockets para atualizações em tempo real.
 * Conectividade: Túnel reverso (Cloudflare Tunnel) com autenticação mútua via TLS/Certs.
2. Arquitetura de Dados (UBL Schema)
O coração do projeto é a tabela events. Cada interação (voz, texto ou ação de código) deve ser registrada como um evento imutável.
 * Campos Essenciais:
   * sequence_id: BigInt (Incremental).
   * actor_id: UUID (User, Ricardo_Agent, ou System).
   * project_id: String (Slug do diretório/projeto).
   * event_type: Enum (MESSAGE_SENT, CODE_CHANGED, TEST_RESULT, HANDOVER).
   * payload: JSONB (O conteúdo da mensagem ou o diff do código).
   * hash: Blake3 (Hash do evento anterior + atual).
   * signature: Ed25519 (Assinatura do ator).
3. Componentes do Backend Rust (Mac Mini)
A. O Orquestrador de Sessão (LLM Office)
Responsável por montar o Context Frame antes de cada invocação da IA.
 * Narrator: Componente que consulta os últimos n eventos do UBL e o estado atual do terminal para compor o prompt do sistema.
 * Affordance Manager: Define o que o Ricardo pode fazer (Ex: ls, cargo check, git commit).
 * Handover Writer: Ao final de cada ciclo, o backend força o Agente a escrever um resumo do estado atual para a próxima sessão.
B. Interface de Voz (The Duplex Bridge)
 * Ingress Webhook: Endpoint que recebe o texto transcrevido pelo Google Nest.
 * Egress Cast: Módulo que converte a resposta de texto do Ricardo em áudio (TTS) e a envia via protocolo Cast para o Nest.
4. O Fluxo de Execução (The "Ricardo" Loop)
 * Recebimento: O Nest envia o texto para o Mac Mini.
 * Registro de Intenção: O evento é inserido no UBL (Railway).
 * Invocação Situada: O Rust monta o contexto (Arquivos locais + Histórico UBL) e chama a LLM.
 * Ação de Código: O Agente altera o código local. O Agente gera um evento CODE_CHANGED no UBL.
 * Validação (Sanity Check): O backend roda cargo check. O resultado é registrado no UBL.
 * Feedback Duplo:
   * Voz: Ricardo fala o status pelo Nest ("Feito, mas deu erro de tipo").
   * Visual: O PWA recebe via WebSocket o evento e atualiza o chat e o log do projeto.
5. Governança e Segurança
 * Imutabilidade: Nenhuma linha do UBL pode ser deletada ou alterada; apenas novos eventos são "appendados".
 * Sandbox: O Agente Ricardo deve rodar em um processo com permissões restritas (limite de CPU/RAM e acesso apenas a pastas específicas).
 * Dreaming Cycle (Background Worker): Processo assíncrono que roda no Mac Mini para ler o log do dia e extrair "Synthesis Notes" (aprendizados sobre o estilo de código do usuário).
6. Plano de Implementação (Roadmap)
 * Semana 1: Implementar o schema do UBL no Postgres (Railway) e o servidor base Axum no Mac Mini.
 * Semana 2: Conectar o Webhook do Google Home e validar a escrita de mensagens via voz no Ledger.
 * Semana 3: Implementar o loop de leitura/escrita de arquivos (Agent Operations) com integração de LLM.
 * Semana 4: Construir o PWA para visualização e continuidade da conversa via texto.
Este blueprint fornece a base para qualquer engenheiro construir o sistema. Gostaria que eu detalhasse agora o "Context Frame" — exatamente o que o engenheiro precisa enviar para a IA para ela não se perder no seu projeto?
