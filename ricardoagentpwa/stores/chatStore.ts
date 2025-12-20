import { useState, useCallback, useEffect } from 'react';
import { Message, MessageType, Project, ChatState, ActionType, AgentAction } from '../types';
import { storage } from '../utils/storage';
import { GoogleGenAI, Type } from "@google/genai";
import { api, extractActionsFromEvents } from '../lib/api';

const playSound = (type: 'sent' | 'received') => {
  try {
    const audio = new Audio(type === 'sent' 
      ? 'https://raw.githubusercontent.com/fedeperin/whatsapp-web-clone/main/assets/audio/sent.mp3'
      : 'https://raw.githubusercontent.com/fedeperin/whatsapp-web-clone/main/assets/audio/received.mp3'
    );
    audio.volume = 0.3;
    audio.play();
  } catch (e) {}
};

export interface TechnicalAnalysis {
  summary: string;
  risks: string[];
  precautions: string[];
  suggestedReplies: string[];
  safetyScore: number; // 0 a 100
}

export function useChatStore() {
  const [state, setState] = useState<ChatState & { 
    previewFile: AgentAction | null, 
    showCommandLog: boolean,
    showHandover: boolean,
    isDarkMode: boolean,
    isLocalEngineOnline: boolean,
    technicalInsight: TechnicalAnalysis | null,
    isAnalyzing: boolean
  }>(() => {
    const savedProjects = storage.load('projects');
    const savedMessages = storage.load('messages');
    const savedDarkMode = storage.load('darkMode') ?? (window.matchMedia('(prefers-color-scheme: dark)').matches);
    
    const hydratedMessages: Record<string, Message[]> = {};
    if (savedMessages) {
      Object.keys(savedMessages).forEach(projectId => {
        hydratedMessages[projectId] = (savedMessages[projectId] || []).map((m: any) => ({
          ...m,
          timestamp: new Date(m.timestamp),
          actions: m.actions?.map((a: any) => ({ ...a, timestamp: new Date(a.timestamp) }))
        }));
      });
    }

    return {
      projects: savedProjects ? savedProjects.map((p: any) => ({...p, updatedAt: new Date(p.updatedAt)})) : [],
      activeProjectId: savedProjects?.[0]?.id || null,
      messages: hydratedMessages,
      isTyping: false,
      isConnected: navigator.onLine,
      isLocalEngineOnline: false,
      previewFile: null,
      showCommandLog: false,
      showHandover: false,
      isDarkMode: savedDarkMode,
      technicalInsight: null,
      isAnalyzing: false
    };
  });

  // Verifica se o servidor está online
  useEffect(() => {
    const checkEngine = async () => {
      const isOnline = await api.checkHealth();
      setState(prev => ({ ...prev, isLocalEngineOnline: isOnline }));
    };
    checkEngine();
    const interval = setInterval(checkEngine, 5000);
    return () => clearInterval(interval);
  }, []);

  useEffect(() => {
    storage.save('projects', state.projects);
    storage.save('messages', state.messages);
    storage.save('darkMode', state.isDarkMode);
  }, [state.projects, state.messages, state.isDarkMode]);

  const generateTechnicalInsight = useCallback(async (actions: AgentAction[]) => {
    if (!actions.length) return;
    
    setState(prev => ({ ...prev, isAnalyzing: true }));
    try {
      const ai = new GoogleGenAI({ apiKey: process.env.API_KEY || '' });
      const prompt = `Você é o Architect Auditor. Analise as ações técnicas do agente Ricardo no terminal do usuário:
      ${JSON.stringify(actions)}
      
      Forneça um JSON contendo:
      - summary: O que ele está tentando fazer agora.
      - risks: Lista de riscos potenciais (segurança, bugs).
      - precautions: O que o usuário deve conferir.
      - suggestedReplies: 3 opções de resposta curta que o usuário pode dar ao Ricardo (Ex: "Prossiga", "Cuidado com isso", "Explique melhor").
      - safetyScore: Score de 0 a 100 de quão segura parece a operação.`;

      const response = await ai.models.generateContent({
        model: 'gemini-3-flash-preview',
        contents: prompt,
        config: {
          responseMimeType: "application/json",
          responseSchema: {
            type: Type.OBJECT,
            properties: {
              summary: { type: Type.STRING },
              risks: { type: Type.ARRAY, items: { type: Type.STRING } },
              precautions: { type: Type.ARRAY, items: { type: Type.STRING } },
              suggestedReplies: { type: Type.ARRAY, items: { type: Type.STRING } },
              safetyScore: { type: Type.NUMBER }
            },
            required: ["summary", "risks", "precautions", "suggestedReplies", "safetyScore"]
          }
        }
      });

      const analysis: TechnicalAnalysis = JSON.parse(response.text || '{}');
      setState(prev => ({ ...prev, technicalInsight: analysis, isAnalyzing: false }));
    } catch (e) {
      console.error("Erro na auditoria:", e);
      setState(prev => ({ ...prev, isAnalyzing: false }));
    }
  }, []);

  const addMessage = useCallback((projectId: string, message: Omit<Message, 'id' | 'status'>) => {
    const newMessage: Message = {
      ...message,
      id: Math.random().toString(36).substring(7),
      status: message.type === MessageType.USER ? 'delivered' : 'read',
      timestamp: new Date()
    };

    if (message.type === MessageType.USER) playSound('sent');
    if (message.type === MessageType.AGENT) playSound('received');

    setState(prev => {
      const projectMsgs = prev.messages[projectId] || [];
      return {
        ...prev,
        messages: { ...prev.messages, [projectId]: [...projectMsgs, newMessage] },
        projects: prev.projects.map(p => p.id === projectId ? { ...p, lastMessage: message.content || 'Ação técnica', updatedAt: new Date() } : p)
      };
    });
  }, []);

  const createProject = useCallback((name: string, description: string) => {
    const newProject: Project = { id: Math.random().toString(36).substring(7), name, description, updatedAt: new Date(), lastMessage: 'Projeto iniciado.' };
    setState(prev => ({ ...prev, projects: [newProject, ...prev.projects], activeProjectId: newProject.id, messages: { ...prev.messages, [newProject.id]: [] } }));
  }, []);

  const processMessage = useCallback(async (projectId: string, userText: string) => {
    setState(prev => ({ ...prev, isTyping: true }));
    
    if (!state.isLocalEngineOnline) {
      setTimeout(() => {
        addMessage(projectId, { 
          type: MessageType.SYSTEM, 
          content: '⚠️ Ricardo Engine Offline. Verifique se o servidor está rodando.', 
          timestamp: new Date() 
        });
        setState(prev => ({ ...prev, isTyping: false }));
      }, 1000);
      return;
    }

    try {
      // Gera um user_id temporário se não existir (deveria vir do auth)
      const userId = storage.load('userId') || crypto.randomUUID();
      storage.save('userId', userId);

      // Envia mensagem para o backend
      const response = await api.sendMessage(projectId, userId, userText);
      
      if (response.status === 'success' && response.reply) {
        // Busca eventos recentes para extrair ações
        try {
          const eventsResponse = await api.getEvents(projectId);
          if (eventsResponse.events && eventsResponse.events.length > 0) {
            const actions = extractActionsFromEvents(eventsResponse.events);
            
            // Pega apenas as ações mais recentes (últimas 5)
            const recentActions = actions.slice(-5).map(action => ({
              type: action.type as ActionType,
              fileName: action.fileName,
              command: action.command,
              details: action.details,
              timestamp: action.timestamp,
            }));

            if (recentActions.length > 0) {
              addMessage(projectId, { 
                type: MessageType.ACTION, 
                content: '', 
                timestamp: new Date(), 
                actions: recentActions 
              });
              generateTechnicalInsight(recentActions);
            }
          }
        } catch (eventsError) {
          console.warn('Could not fetch events:', eventsError);
        }

        // Adiciona a resposta do agente
        addMessage(projectId, { 
          type: MessageType.AGENT, 
          content: response.reply, 
          timestamp: new Date() 
        });
      } else {
        throw new Error('Invalid response from server');
      }
    } catch (error) {
      console.error('Error processing message:', error);
      addMessage(projectId, { 
        type: MessageType.SYSTEM, 
        content: `❌ Erro ao processar mensagem: ${error instanceof Error ? error.message : 'Erro desconhecido'}`, 
        timestamp: new Date() 
      });
    } finally {
      setState(prev => ({ ...prev, isTyping: false }));
    }
  }, [state.isLocalEngineOnline, addMessage, generateTechnicalInsight]);

  const toggleDarkMode = useCallback(() => setState(prev => ({ ...prev, isDarkMode: !prev.isDarkMode })), []);
  const setActiveProject = useCallback((projectId: string) => setState(prev => ({ ...prev, activeProjectId: projectId, technicalInsight: null })), []);
  const toggleCommandLog = useCallback(() => setState(prev => ({ ...prev, showCommandLog: !prev.showCommandLog })), []);
  const toggleHandover = useCallback(() => setState(prev => ({ ...prev, showHandover: !prev.showHandover })), []);
  const setPreviewFile = useCallback((action: AgentAction | null) => setState(prev => ({ ...prev, previewFile: action })), []);

  const setConnected = useCallback((connected: boolean) => {
    setState(prev => ({ ...prev, isConnected: connected }));
  }, []);

  return {
    state,
    setActiveProject,
    addMessage,
    createProject,
    processMessage,
    setPreviewFile,
    toggleCommandLog,
    toggleHandover,
    toggleDarkMode,
    setConnected
  };
}
