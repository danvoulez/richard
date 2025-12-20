"use client"

import type React from "react"
import type { Project } from "../../types"
import { Menu, MoreVertical, WifiOff, Moon, Sun, Monitor, ListTree, ClipboardCheck } from "lucide-react"

interface HeaderProps {
  project?: Project
  isConnected: boolean
  isLocalEngineOnline?: boolean
  isDarkMode: boolean
  onMenuClick?: () => void
  onLogToggle?: () => void
  onHandoverToggle?: () => void
  onThemeToggle?: () => void
  showLog?: boolean
}

export const Header: React.FC<HeaderProps> = ({
  project,
  isConnected,
  isLocalEngineOnline,
  isDarkMode,
  onMenuClick,
  onLogToggle,
  onHandoverToggle,
  onThemeToggle,
  showLog,
}) => {
  return (
    <header className="glass-effect text-wa px-4 py-3 flex items-center justify-between shadow-lg z-30 shrink-0 border-b border-wa-border/30 backdrop-blur-xl">
      <div className="flex items-center gap-3">
        <button onClick={onMenuClick} className="md:hidden hover:bg-primary/10 p-2 rounded-xl transition-all">
          <Menu className="w-6 h-6 text-wa" />
        </button>
        <div className="relative">
          <div className="relative w-11 h-11 rounded-full bg-gradient-to-br from-primary to-accent flex items-center justify-center text-xl font-bold shadow-lg">
            <div className="absolute inset-0.5 rounded-full bg-wa-secondary flex items-center justify-center">
              <span className="gradient-text">{project?.name[0] || "R"}</span>
            </div>
          </div>
          <div
            className={`absolute -bottom-0.5 -right-0.5 w-4 h-4 rounded-full border-2 border-wa-secondary shadow-lg ${
              isConnected ? "bg-green-400 pulse-glow" : "bg-red-400 animate-pulse"
            }`}
          />
        </div>
        <div>
          <h1 className="font-bold text-base leading-tight flex items-center gap-2 text-wa">
            <span className="gradient-text">Ricardo Agent</span>
            {!isConnected && <WifiOff className="w-3 h-3 text-red-400" />}
          </h1>
          <p className="text-[11px] text-wa-text-secondary flex items-center gap-1.5">
            <Monitor className={`w-3 h-3 ${isLocalEngineOnline ? "text-primary" : "text-red-400"}`} />
            <span className={isLocalEngineOnline ? "text-primary font-semibold" : "text-red-400 font-bold"}>
              {isLocalEngineOnline ? "PC Conectado" : "PC Offline"}
            </span>
            {project && (
              <>
                <span className="opacity-40">•</span>
                <span className="opacity-70 truncate max-w-[120px]" title={project.name}>
                  {project.name}
                </span>
              </>
            )}
          </p>
        </div>
      </div>

      <div className="flex items-center gap-1 md:gap-2">
        <button
          onClick={onThemeToggle}
          className="p-2.5 rounded-xl hover:bg-primary/10 text-wa-text-secondary hover:text-primary transition-all"
          title="Alternar Tema"
        >
          {isDarkMode ? <Sun className="w-5 h-5" /> : <Moon className="w-5 h-5" />}
        </button>

        <button
          onClick={onHandoverToggle}
          title="Ver Handover"
          className="p-2.5 rounded-xl hover:bg-primary/10 text-wa-text-secondary hover:text-primary transition-all"
        >
          <ClipboardCheck className="w-5 h-5" />
        </button>
        <button
          onClick={onLogToggle}
          title="Histórico Técnico"
          className={`p-2.5 rounded-xl transition-all ${
            showLog
              ? "bg-gradient-to-br from-primary to-accent text-white shadow-lg"
              : "hover:bg-primary/10 text-wa-text-secondary hover:text-primary"
          }`}
        >
          <ListTree className="w-5 h-5" />
        </button>

        <div className="h-6 w-px bg-wa-border/30 hidden md:block mx-1"></div>
        <button 
          onClick={() => {
            // Menu de opções - placeholder para funcionalidade futura
            // TODO: Implementar dropdown de opções
          }}
          className="p-2.5 rounded-xl hover:bg-primary/10 text-wa-text-secondary hover:text-primary transition-all"
          title="Mais opções"
        >
          <MoreVertical className="w-5 h-5" />
        </button>
      </div>
    </header>
  )
}
