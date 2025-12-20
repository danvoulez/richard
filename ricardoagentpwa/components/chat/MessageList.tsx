import React, { useEffect, useRef } from 'react';
import { Message, AgentAction } from '../../types';
import { ChatBubble } from './ChatBubble';

interface MessageListProps {
  messages: Message[];
  isTyping: boolean;
  onActionClick?: (action: AgentAction) => void;
}

export const MessageList: React.FC<MessageListProps> = ({ messages, isTyping, onActionClick }) => {
  const scrollRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (scrollRef.current) {
      scrollRef.current.scrollTop = scrollRef.current.scrollHeight;
    }
  }, [messages, isTyping]);

  return (
    <div ref={scrollRef} className="flex-1 overflow-y-auto p-4 md:p-8 space-y-2 relative transition-colors duration-300 chat-scroll">
      <div className="absolute inset-0 chat-bg pointer-events-none" />
      
      <div className="relative z-10 flex flex-col min-h-full">
        {messages.length === 0 && (
          <div className="flex-1 flex items-center justify-center">
            <div className="text-center space-y-4 max-w-md">
              <div className="w-20 h-20 mx-auto bg-gradient-to-br from-primary/20 to-accent/20 rounded-3xl flex items-center justify-center backdrop-blur-sm">
                <span className="text-4xl">🤖</span>
              </div>
              <div>
                <h3 className="text-lg font-bold text-wa mb-2">Comece uma conversa</h3>
                <p className="text-sm text-wa-text-secondary">
                  Envie uma mensagem para o Ricardo e comece a trabalhar juntos
                </p>
              </div>
            </div>
          </div>
        )}
        
        {messages.length > 0 && (
          <div className="flex justify-center mb-6">
            <span className="bg-wa-secondary/20 text-wa-text-secondary text-[9px] px-3 py-1.5 rounded-md shadow-sm uppercase font-bold tracking-widest border border-wa-border/30 backdrop-blur-sm">
              🔒 Criptografia de ponta a ponta
            </span>
          </div>
        )}

        {messages.map((msg, index) => (
          <ChatBubble key={msg.id || index} message={msg} onActionClick={onActionClick} />
        ))}

        {isTyping && (
          <div className="flex justify-start mb-2 animate-in slide-in-from-left-4">
            <div className="bg-wa-agent px-3 py-2 rounded-lg rounded-tl-none border border-wa shadow-sm flex items-center gap-1">
              <div className="w-1.5 h-1.5 bg-wa-text-secondary rounded-full animate-bounce [animation-delay:-0.3s]"></div>
              <div className="w-1.5 h-1.5 bg-wa-text-secondary rounded-full animate-bounce [animation-delay:-0.15s]"></div>
              <div className="w-1.5 h-1.5 bg-wa-text-secondary rounded-full animate-bounce"></div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};
