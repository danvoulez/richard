import React, { useState } from 'react';
import { X, FolderPlus, Info } from 'lucide-react';

interface NewProjectModalProps {
  onClose: () => void;
  onCreate: (name: string, description: string) => void;
}

export const NewProjectModal: React.FC<NewProjectModalProps> = ({ onClose, onCreate }) => {
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (name.trim()) {
      onCreate(name.trim(), description.trim());
      onClose();
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/60 backdrop-blur-sm animate-in fade-in duration-200">
      <div className="bg-wa-agent w-full max-w-md rounded-2xl shadow-2xl flex flex-col overflow-hidden border border-wa transition-colors">
        <div className="px-6 py-4 bg-wa-secondary text-wa flex items-center justify-between border-b border-wa">
          <div className="flex items-center gap-3">
            <FolderPlus className="w-6 h-6 text-wa-primary" />
            <h3 className="font-bold text-lg text-wa">Novo Projeto</h3>
          </div>
          <button onClick={onClose} className="p-2 hover:bg-wa-bg rounded-full transition-colors">
            <X className="w-6 h-6 text-wa" />
          </button>
        </div>

        <form onSubmit={handleSubmit} className="p-6 space-y-4 bg-wa-bg/30">
          <div className="space-y-1">
            <label className="text-xs font-bold text-wa-text-secondary uppercase tracking-wider ml-1">Nome do Projeto</label>
            <input 
              autoFocus
              required
              type="text"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="Ex: API de Pagamentos"
              className="w-full bg-wa-agent border border-wa rounded-xl px-4 py-3 text-wa outline-none focus:border-wa-primary transition-all shadow-sm"
            />
          </div>

          <div className="space-y-1">
            <label className="text-xs font-bold text-wa-text-secondary uppercase tracking-wider ml-1">Descrição</label>
            <textarea 
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              placeholder="Descreva o que este projeto faz..."
              rows={3}
              className="w-full bg-wa-agent border border-wa rounded-xl px-4 py-3 text-wa outline-none focus:border-wa-primary transition-all shadow-sm resize-none"
            />
          </div>

          <div className="bg-blue-500/10 border border-blue-500/20 rounded-xl p-3 flex gap-3 text-blue-600 dark:text-blue-400">
            <Info className="w-5 h-5 shrink-0" />
            <p className="text-[11px] leading-relaxed">
              Ao criar um projeto novo, o Ricardo Agent ficará pronto para gerenciar o contexto e o histórico de arquivos desse diretório específico no seu computador.
            </p>
          </div>

          <div className="flex justify-end gap-3 pt-4">
            <button 
              type="button"
              onClick={onClose}
              className="px-6 py-2 text-wa-text-secondary font-bold text-sm hover:text-wa transition-colors"
            >
              Cancelar
            </button>
            <button 
              type="submit"
              disabled={!name.trim()}
              className="px-8 py-2 bg-wa-primary text-white font-bold text-sm rounded-lg hover:brightness-110 shadow-md transition-all active:scale-95 disabled:opacity-50 disabled:active:scale-100"
            >
              Criar Projeto
            </button>
          </div>
        </form>
      </div>
    </div>
  );
};
