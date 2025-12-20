import React from 'react';
import { Message, MessageType, ActionType } from '../../types';
import { X, CheckCircle2, FileCode, Terminal, Clock, ShieldCheck } from 'lucide-react';

interface HandoverModalProps {
  messages: Message[];
  projectName: string;
  onClose: () => void;
}

export const HandoverModal: React.FC<HandoverModalProps> = ({ messages, projectName, onClose }) => {
  const actions = messages.filter(m => m.type === MessageType.ACTION).flatMap(m => m.actions || []);
  
  const filesRead = Array.from(new Set(actions.filter(a => a.type === ActionType.CODE_READ).map(a => a.fileName)));
  const filesChanged = Array.from(new Set(actions.filter(a => a.type === ActionType.CODE_CHANGED).map(a => a.fileName)));
  const commandsRun = actions.filter(a => a.type === ActionType.CMD_EXECUTED);

  return (
    <div 
      className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/60 backdrop-blur-sm animate-in fade-in duration-200"
      onClick={onClose}
    >
      <div 
        className="bg-wa-agent w-full max-w-2xl rounded-2xl shadow-2xl flex flex-col max-h-[85vh] overflow-hidden border border-wa-border/30 transition-colors"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="px-6 py-4 glass-effect text-wa flex items-center justify-between border-b border-wa-border/30">
          <div className="flex items-center gap-3">
            <ShieldCheck className="w-6 h-6 text-wa-primary" />
            <div>
              <h3 className="font-bold text-lg text-wa">Resumo de Handover</h3>
              <p className="text-xs text-wa-text-secondary">{projectName}</p>
            </div>
          </div>
          <button onClick={onClose} className="p-2 hover:bg-wa-bg rounded-full transition-colors">
            <X className="w-6 h-6 text-wa" />
          </button>
        </div>

        <div className="flex-1 overflow-y-auto p-6 space-y-8 bg-wa-bg/50">
          <section>
            <h4 className="flex items-center gap-2 text-sm font-bold text-wa-text-secondary uppercase tracking-widest mb-4">
              <FileCode className="w-4 h-4" /> Arquivos Processados
            </h4>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
              <div className="p-3 bg-blue-500/10 rounded-xl border border-blue-500/20">
                <p className="text-[10px] font-bold text-blue-500 uppercase mb-2">Leitura</p>
                <ul className="text-sm text-wa space-y-1">
                  {filesRead.length > 0 ? filesRead.map(f => <li key={f} className="flex items-center gap-2">✓ {f}</li>) : <li className="opacity-50 italic">Nenhum</li>}
                </ul>
              </div>
              <div className="p-3 bg-orange-500/10 rounded-xl border border-orange-500/20">
                <p className="text-[10px] font-bold text-orange-500 uppercase mb-2">Alterações</p>
                <ul className="text-sm text-wa space-y-1">
                  {filesChanged.length > 0 ? filesChanged.map(f => <li key={f} className="flex items-center gap-2">✎ {f}</li>) : <li className="opacity-50 italic">Nenhuma</li>}
                </ul>
              </div>
            </div>
          </section>

          <section>
            <h4 className="flex items-center gap-2 text-sm font-bold text-wa-text-secondary uppercase tracking-widest mb-4">
              <Terminal className="w-4 h-4" /> Comandos Executados
            </h4>
            <div className="bg-wa-bg/50 rounded-xl p-4 font-mono text-xs text-wa space-y-2 border border-wa-border/30 shadow-inner">
              {commandsRun.length > 0 ? commandsRun.map((c, i) => (
                <div key={i} className="flex items-start gap-2">
                  <span className="text-primary opacity-70">$</span>
                  <span className="text-wa">{c.command}</span>
                </div>
              )) : <p className="opacity-50 italic text-wa-text-secondary">Nenhum comando registrado</p>}
            </div>
          </section>

          <section className="bg-wa-agent rounded-xl p-4 border border-wa">
            <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
              <div className="flex items-center gap-2 text-wa-text-secondary">
                <Clock className="w-4 h-4" />
                <span className="text-sm font-medium">Sessão finalizada com sucesso</span>
              </div>
              <div className="flex items-center gap-1 text-wa-primary font-bold text-sm">
                <CheckCircle2 className="w-4 h-4" />
                Status: Pronto
              </div>
            </div>
          </section>
        </div>

        <div className="p-4 border-t border-wa-border/30 glass-effect flex justify-end gap-3">
          <button 
            onClick={() => {
              // Exportar logs - placeholder para funcionalidade futura
              // TODO: Implementar exportação de logs
              const data = {
                projectName,
                filesRead,
                filesChanged,
                commandsRun: commandsRun.map(c => c.command),
                timestamp: new Date().toISOString()
              };
              const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
              const url = URL.createObjectURL(blob);
              const a = document.createElement('a');
              a.href = url;
              a.download = `handover-${projectName}-${Date.now()}.json`;
              a.click();
              URL.revokeObjectURL(url);
            }}
            className="px-6 py-2 text-wa-text-secondary font-bold text-sm hover:text-primary transition-colors"
            title="Exportar resumo em JSON"
          >
            Exportar Logs
          </button>
          <button 
            onClick={onClose}
            className="px-8 py-2 bg-gradient-to-br from-primary to-accent text-white font-bold text-sm rounded-lg hover:shadow-lg shadow-md transition-all active:scale-95"
          >
            Concluído
          </button>
        </div>
      </div>
    </div>
  );
};
