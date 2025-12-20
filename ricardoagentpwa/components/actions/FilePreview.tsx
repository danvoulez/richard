import React, { useState } from 'react';
import { AgentAction } from '../../types';
import { X, Copy, Check } from 'lucide-react';

interface FilePreviewProps {
  action: AgentAction;
  onClose: () => void;
}

export const FilePreview: React.FC<FilePreviewProps> = ({ action, onClose }) => {
  const [copied, setCopied] = useState(false);

  const handleCopy = async () => {
    const content = action.details || '';
    try {
      await navigator.clipboard.writeText(content);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch (err) {
      console.error('Falha ao copiar:', err);
    }
  };

  return (
    <div 
      className="fixed inset-0 z-[60] flex items-center justify-center p-4 bg-black/60 backdrop-blur-sm animate-in fade-in duration-200"
      onClick={onClose}
    >
      <div 
        className="bg-wa-agent w-full max-w-3xl rounded-xl shadow-2xl flex flex-col max-h-[80vh] overflow-hidden border border-wa-border/30 transition-colors"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between px-4 py-3 glass-effect border-b border-wa-border/30">
          <h3 className="text-wa font-mono text-sm truncate flex-1" title={action.fileName || 'Preview'}>
            {action.fileName || 'Preview'}
          </h3>
          <div className="flex items-center gap-2">
            <button 
              onClick={handleCopy}
              className="p-2 hover:bg-primary/10 rounded-lg text-wa-text-secondary hover:text-primary transition-all"
              title="Copiar conteúdo"
            >
              {copied ? <Check className="w-5 h-5 text-green-500" /> : <Copy className="w-5 h-5" />}
            </button>
            <button 
              onClick={onClose}
              className="p-2 hover:bg-primary/10 rounded-lg text-wa-text-secondary hover:text-primary transition-all"
              title="Fechar"
            >
              <X className="w-5 h-5" />
            </button>
          </div>
        </div>
        <div className="flex-1 overflow-auto p-4 font-mono text-sm leading-relaxed text-wa bg-wa-bg/30">
          <pre className="whitespace-pre-wrap break-words">
            <code>{action.details || '// Sem conteúdo'}</code>
          </pre>
        </div>
        <div className="px-4 py-3 glass-effect border-t border-wa-border/30 flex justify-end">
          <button 
            onClick={onClose}
            className="px-6 py-2 bg-gradient-to-br from-primary to-accent text-white rounded-lg text-sm font-bold shadow-md hover:shadow-lg active:scale-95 transition-all"
          >
            Fechar
          </button>
        </div>
      </div>
    </div>
  );
};
