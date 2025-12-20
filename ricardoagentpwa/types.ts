export enum MessageType {
  USER = 'USER',
  AGENT = 'AGENT',
  SYSTEM = 'SYSTEM',
  ACTION = 'ACTION'
}

export enum ActionType {
  CODE_READ = 'CODE_READ',
  CODE_CHANGED = 'CODE_CHANGED',
  CMD_EXECUTED = 'CMD_EXECUTED',
  ERROR = 'ERROR'
}

export interface AgentAction {
  type: ActionType;
  fileName?: string;
  command?: string;
  details?: string;
  timestamp: Date;
}

export interface Message {
  id: string;
  type: MessageType;
  content: string;
  timestamp: Date;
  status: 'sending' | 'delivered' | 'read';
  actions?: AgentAction[];
}

export interface Project {
  id: string;
  name: string;
  description: string;
  lastMessage?: string;
  updatedAt: Date;
}

export interface ChatState {
  projects: Project[];
  activeProjectId: string | null;
  messages: Record<string, Message[]>;
  isTyping: boolean;
  isConnected: boolean;
}
