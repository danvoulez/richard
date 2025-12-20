import React from 'react';
import { Message, MessageType, ActionType } from '../../types';
import { TechnicalAnalysis } from '../../stores/chatStore';
import { Terminal, Eye, Edit3, ShieldAlert, Sparkles, Loader2, Info, AlertTriangle, ShieldCheck, Zap } from 'lucide-react';

interface CommandLogProps {
  messages: Message[];
  onActionClick: (action: any) => void;
  insight: TechnicalAnalysis | null;
  isAnalyzing: boolean;
  onSuggestionClick: (text: string) => void;
}

export const CommandLog: React.FC<CommandLogProps> = ({ 
  messages, 
  onActionClick, 
  insight, 
  isAnalyzing,
  onSuggestionClick
}) => {
  const allActions = messages
    .filter(m => m.type === MessageType.ACTION)
    .flatMap(m => m.actions || []);

  const getSafetyColor = (score: number) => {
    if (score > 80) return 'text-green-500 bg-green-500/10';
    if (score > 50) return 'text-orange-500 bg-orange-500/10';
    return 'text-red-500 bg-red-500/10';
  };

  return (
    <div className="w-80 h-full bg-wa-agent/50 backdrop-blur-sm border-l border-wa-border/30 flex flex-col animate-in slide-in-from-right duration-300 shrink-0 transition-colors">
      <div className="p-4 border-b border-wa-border/30 bg-wa-secondary/50 backdrop-blur-sm flex items-center justify-between">
        <h2 className="font-semibold text-wa flex items-center gap-2">
           <Terminal className="w-4 h-4 text-wa-primary" />
           Auditoria Técnica
        </h2>
        <span className="bg-wa-primary/20 text-wa-primary text-[10px] px-2 py-0.5 rounded-full font-bold">{allActions.length}</span>
      </div>

      <div className="flex-1 overflow-y-auto p-3 space-y-4">
        {/* Architect Insight Section */}
        <section className="bg-indigo-500/5 dark:bg-indigo-500/10 border border-indigo-500/20 rounded-xl overflow-hidden animate-in fade-in zoom-in-95 duration-500">
           <div className="bg-indigo-500/10 px-3 py-2 border-b border-indigo-500/20 flex items-center justify-between">
              <span className="text-[10px] font-bold text-indigo-600 dark:text-indigo-400 uppercase tracking-widest flex items-center gap-1.5">
                <Sparkles className="w-3.5 h-3.5" /> Auditoria Gemini
              </span>
              {isAnalyzing && <Loader2 className="w-3.5 h-3.5 text-indigo-500 animate-spin" />}
           </div>
           
           <div className="p-3 text-xs text-wa space-y-3">
              {isAnalyzing ? (
                <div className="space-y-2 py-2">
                   <div className="h-2 bg-indigo-500/10 rounded w-3/4 animate-pulse"></div>
                   <div className="h-2 bg-indigo-500/10 rounded w-full animate-pulse"></div>
                </div>
              ) : insight ? (
                <>
                  <div className="flex items-center justify-between mb-2">
                    <span className="font-bold flex items-center gap-1.5">
                      {insight.safetyScore > 70 ? <ShieldCheck className="w-4 h-4 text-green-500" /> : <AlertTriangle className="w-4 h-4 text-orange-500" />}
                      Status de Segurança
                    </span>
                    <span className={`px-2 py-0.5 rounded text-[10px] font-bold ${getSafetyColor(insight.safetyScore)}`}>
                      {insight.safetyScore}%
                    </span>
                  </div>

                  <div className="bg-wa-bg/40 p-2 rounded-lg border border-wa italic">
                    "{insight.summary}"
                  </div>

                  {insight.risks.length > 0 && (
                    <div className="space-y-1">
                      <p className="text-[10px] uppercase font-bold text-red-500/70">Riscos Detectados</p>
                      {insight.risks.map((r, i) => (
                        <div key={i} className="flex items-start gap-1.5 text-red-600 dark:text-red-400">
                          <ShieldAlert className="w-3 h-3 mt-0.5 shrink-0" />
                          <span>{r}</span>
                        </div>
                      ))}
                    </div>
                  )}

                  {/* SUGGESTED REPLIES */}
                  <div className="pt-2 border-t border-wa">
                    <p className="text-[10px] uppercase font-bold text-indigo-500/70 mb-2 flex items-center gap-1">
                      <Zap className="w-3 h-3" /> Sugestões de Resposta
                    </p>
                    <div className="flex flex-wrap gap-2">
                      {insight.suggestedReplies.map((text, i) => (
                        <button
                          key={i}
                          onClick={() => onSuggestionClick(text)}
                          className="bg-indigo-500/10 hover:bg-indigo-500/20 border border-indigo-500/20 text-indigo-600 dark:text-indigo-400 px-2 py-1 rounded-md text-[10px] font-medium transition-all active:scale-95"
                        >
                          {text}
                        </button>
                      ))}
                    </div>
                  </div>
                </>
              ) : (
                <p className="text-wa-text-secondary italic flex items-center gap-2">
                  <Info className="w-3.5 h-3.5" /> Aguardando ações técnicas para iniciar auditoria...
                </p>
              )}
           </div>
        </section>

        {/* Action History */}
        <div>
          <h3 className="text-[10px] font-bold text-wa-text-secondary uppercase tracking-widest px-1 mb-2">Histórico</h3>
          <div className="space-y-2">
            {allActions.length === 0 ? (
              <div className="p-8 text-center bg-wa-bg/50 rounded-xl border border-dashed border-wa opacity-40">
                <p className="text-xs">Zero logs.</p>
              </div>
            ) : (
              allActions.map((action, idx) => (
                <div 
                  key={idx}
                  onClick={() => onActionClick(action)}
                  className="p-3 rounded-xl border border-wa hover:border-wa-primary hover:bg-wa-bg cursor-pointer transition-all bg-wa-agent/50"
                >
                  <div className="flex items-start gap-3">
                    <div className={`p-1.5 rounded-lg ${
                      action.type === ActionType.CODE_READ ? 'bg-blue-500/10 text-blue-500' :
                      action.type === ActionType.CODE_CHANGED ? 'bg-orange-500/10 text-orange-500' :
                      'bg-wa-primary/10 text-wa-primary'
                    }`}>
                      {action.type === ActionType.CODE_READ && <Eye className="w-4 h-4" />}
                      {action.type === ActionType.CODE_CHANGED && <Edit3 className="w-4 h-4" />}
                      {action.type === ActionType.CMD_EXECUTED && <Terminal className="w-4 h-4" />}
                    </div>
                    <div className="flex-1 min-w-0">
                      <p className="text-[9px] font-black text-wa-text-secondary uppercase mb-0.5 opacity-70">
                        {action.type.replace('_', ' ')}
                      </p>
                      <p className="text-xs text-wa truncate font-mono">
                        {action.fileName || action.command}
                      </p>
                    </div>
                  </div>
                </div>
              )).reverse()
            )}
          </div>
        </div>
      </div>
      
      <div className="p-3 bg-wa-bg border-t border-wa text-[10px] text-wa-text-secondary flex items-center gap-2">
        <ShieldCheck className="w-3 h-3 text-wa-primary" />
        Auditoria de integridade ativa.
      </div>
    </div>
  );
};
