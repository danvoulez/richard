/**
 * API Service para comunicação com o backend Rust do Ricardo
 */

const API_BASE = import.meta.env.VITE_API_URL || 'http://localhost:3000';
const WS_BASE = import.meta.env.VITE_WS_URL || 'ws://localhost:3000';

export interface ChatRequest {
  project_id: string;
  user_id: string;
  message: string;
}

export interface ChatResponse {
  status: string;
  reply: string;
}

export interface UblEvent {
  sequence_id: number;
  project_id: string;
  actor_id: string;
  role: string;
  event_type: string;
  payload: any;
  created_at: string;
  prev_hash: string;
  curr_hash: string;
  signature: string;
}

export interface EventsResponse {
  status: string;
  events: UblEvent[];
}

export interface HandoverResponse {
  status: string;
  handover: string;
}

export const api = {
  /**
   * Verifica se o servidor está online
   */
  async checkHealth(): Promise<boolean> {
    try {
      const response = await fetch(`${API_BASE}/health`, {
        signal: AbortSignal.timeout(2000),
      });
      return response.ok;
    } catch {
      return false;
    }
  },

  /**
   * Envia uma mensagem para o agente Ricardo
   */
  async sendMessage(
    projectId: string,
    userId: string,
    message: string
  ): Promise<ChatResponse> {
    const response = await fetch(`${API_BASE}/api/chat`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        project_id: projectId,
        user_id: userId,
        message,
      }),
    });

    if (!response.ok) {
      throw new Error(`HTTP error! status: ${response.status}`);
    }

    return response.json();
  },

  /**
   * Busca eventos do UBL para um projeto
   */
  async getEvents(projectId: string): Promise<EventsResponse> {
    const response = await fetch(`${API_BASE}/api/projects/${projectId}/events`);

    if (!response.ok) {
      throw new Error(`HTTP error! status: ${response.status}`);
    }

    return response.json();
  },

  /**
   * Gera um resumo de handover para o projeto
   */
  async generateHandover(projectId: string): Promise<HandoverResponse> {
    const response = await fetch(`${API_BASE}/api/projects/${projectId}/handover`, {
      method: 'POST',
    });

    if (!response.ok) {
      throw new Error(`HTTP error! status: ${response.status}`);
    }

    return response.json();
  },

  /**
   * URL base do WebSocket
   */
  getWebSocketUrl(): string {
    return `${WS_BASE}/ws`;
  },
};

/**
 * Extrai ações do agente a partir dos eventos do UBL
 */
export function extractActionsFromEvents(events: UblEvent[]): Array<{
  type: string;
  fileName?: string;
  command?: string;
  details?: string;
  timestamp: Date;
}> {
  const actions: Array<{
    type: string;
    fileName?: string;
    command?: string;
    details?: string;
    timestamp: Date;
  }> = [];

  for (const event of events) {
    if (event.event_type === 'CODE_READ' || event.event_type === 'CODE_CHANGED') {
      const filePath = event.payload?.file_path || event.payload?.path;
      if (filePath) {
        actions.push({
          type: event.event_type,
          fileName: filePath,
          details: event.payload?.size ? `${event.payload.size} bytes` : undefined,
          timestamp: new Date(event.created_at),
        });
      }
    } else if (event.event_type === 'CMD_EXECUTED') {
      const command = event.payload?.command;
      if (command) {
        actions.push({
          type: event.event_type,
          command,
          details: event.payload?.output || event.payload?.stderr,
          timestamp: new Date(event.created_at),
        });
      }
    } else if (event.event_type === 'ERROR') {
      actions.push({
        type: 'ERROR',
        details: event.payload?.error || event.payload?.message || 'Erro desconhecido',
        timestamp: new Date(event.created_at),
      });
    }
  }

  return actions;
}

