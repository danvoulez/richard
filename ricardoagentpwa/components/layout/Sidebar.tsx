import React, { useState, useEffect } from 'react';
import { Project } from '../../types';
import { Search, MessageSquare, PlusCircle, Settings, Download } from 'lucide-react';

interface SidebarProps {
  projects: Project[];
  activeId: string | null;
  onProjectSelect: (id: string) => void;
  onNewProjectClick: () => void;
}

export const Sidebar: React.FC<SidebarProps> = ({ projects, activeId, onProjectSelect, onNewProjectClick }) => {
  const [searchTerm, setSearchTerm] = useState('');
  const [installPrompt, setInstallPrompt] = useState<any>(null);

  useEffect(() => {
    window.addEventListener('beforeinstallprompt', (e) => {
      e.preventDefault();
      setInstallPrompt(e);
    });
  }, []);

  const handleInstall = () => {
    if (installPrompt) {
      installPrompt.prompt();
      installPrompt.userChoice.then((choice: any) => {
        if (choice.outcome === 'accepted') setInstallPrompt(null);
      });
    }
  };

  const filteredProjects = projects.filter(p => 
    p.name.toLowerCase().includes(searchTerm.toLowerCase()) ||
    p.description.toLowerCase().includes(searchTerm.toLowerCase())
  );

  return (
    <div className="w-full md:w-80 h-full bg-wa-agent flex flex-col border-r border-wa flex-shrink-0 transition-colors duration-300">
      <div className="p-3 bg-wa-secondary/50 backdrop-blur-sm flex items-center justify-between shrink-0 border-b border-wa-border/30">
        <div className="w-10 h-10 rounded-full bg-gradient-to-br from-primary to-accent border-2 border-wa-border overflow-hidden shadow-lg">
          <div className="w-full h-full flex items-center justify-center text-white font-bold text-sm">
            R
          </div>
        </div>
        <div className="flex gap-4 text-wa-text-secondary">
          <button 
            onClick={onNewProjectClick}
            title="Novo Projeto"
            className="hover:text-wa-primary transition-colors focus:outline-none"
          >
            <PlusCircle className="w-5 h-5" />
          </button>
          <button
            onClick={() => {
              // Mensagens - placeholder para funcionalidade futura
              // TODO: Implementar visualização de mensagens
            }}
            title="Mensagens"
            className="hover:text-wa-primary transition-colors focus:outline-none"
          >
            <MessageSquare className="w-5 h-5" />
          </button>
          <button
            onClick={() => {
              // Configurações - placeholder para funcionalidade futura
              // TODO: Implementar modal de configurações
            }}
            title="Configurações"
            className="hover:text-wa-primary transition-colors focus:outline-none"
          >
            <Settings className="w-5 h-5" />
          </button>
        </div>
      </div>

      {installPrompt && (
        <div className="bg-wa-primary/10 p-3 flex items-center justify-between border-b border-wa animate-pulse">
           <div className="flex items-center gap-2 text-wa-primary font-bold text-[10px] uppercase">
             <Download className="w-4 h-4" /> Instalar App
           </div>
           <button onClick={handleInstall} className="bg-wa-primary text-white text-[10px] font-bold px-3 py-1 rounded shadow-sm">INSTALAR</button>
        </div>
      )}

      <div className="p-2 border-b border-wa shrink-0">
        <div className="flex items-center gap-2 bg-wa-bg rounded-lg px-3 py-1.5 focus-within:bg-wa-agent transition-all">
          <Search className="w-4 h-4 text-wa-text-secondary" />
          <input 
            type="text" 
            placeholder="Pesquisar..." 
            value={searchTerm}
            onChange={(e) => setSearchTerm(e.target.value)}
            className="bg-transparent text-sm w-full outline-none text-wa placeholder:text-wa-text-secondary"
          />
        </div>
      </div>

      <div className="flex-1 overflow-y-auto">
        {filteredProjects.length === 0 ? (
          <div className="p-8 text-center">
            <p className="text-sm text-wa-text-secondary">Nenhum projeto encontrado.</p>
            <button 
              onClick={onNewProjectClick}
              className="mt-4 text-wa-primary font-bold text-sm hover:underline"
            >
              Criar primeiro projeto
            </button>
          </div>
        ) : (
          filteredProjects.map(project => (
            <div 
              key={project.id}
              onClick={() => onProjectSelect(project.id)}
              className={`flex items-center gap-3 p-3 cursor-pointer border-b border-wa-border/30 hover:bg-wa-bg/50 transition-all duration-200 ${
                activeId === project.id 
                  ? 'bg-wa-bg/80 border-l-4 border-l-primary shadow-sm' 
                  : ''
              }`}
            >
              <div className={`w-12 h-12 rounded-full flex items-center justify-center font-bold shrink-0 transition-all ${
                activeId === project.id
                  ? 'bg-gradient-to-br from-primary to-accent text-white shadow-lg scale-105'
                  : 'bg-wa-primary/10 text-wa-primary'
              }`}>
                {project.name[0].toUpperCase()}
              </div>
              <div className="flex-1 min-w-0">
                <div className="flex justify-between mb-0.5">
                  <h3 className="font-semibold text-sm text-wa truncate">{project.name}</h3>
                  <span className="text-[10px] text-wa-text-secondary">{new Date(project.updatedAt).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}</span>
                </div>
                <p className="text-xs text-wa-text-secondary truncate">{project.lastMessage}</p>
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
};
