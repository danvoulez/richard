"use client"

import type React from "react"
import { useState, useEffect } from "react"
import { Header } from "./components/layout/Header"
import { Sidebar } from "./components/layout/Sidebar"
import { MessageList } from "./components/chat/MessageList"
import { ChatInput } from "./components/chat/ChatInput"
import { CommandLog } from "./components/actions/CommandLog"
import { FilePreview } from "./components/actions/FilePreview"
import { HandoverModal } from "./components/ui/HandoverModal"
import { NewProjectModal } from "./components/ui/NewProjectModal"
import { useChatStore } from "./stores/chatStore"
import { useWebSocket } from "./hooks/useWebSocket"
import { MessageType } from "./types"
import { WifiOff, AlertCircle, Sparkles } from "lucide-react"

const App: React.FC = () => {
  const {
    state,
    setActiveProject,
    addMessage,
    createProject,
    processMessage,
    setPreviewFile,
    toggleCommandLog,
    toggleHandover,
    toggleDarkMode,
    setConnected,
  } = useChatStore()

  // WebSocket para atualizações em tempo real
  const { isConnected } = useWebSocket(true, (message) => {
    if (message.type === 'chat_response' && message.project_id) {
      const projectId = message.project_id;
      if (message.response) {
        addMessage(projectId, {
          type: MessageType.AGENT,
          content: message.response,
          timestamp: new Date(),
        });
      }
    }
  });

  useEffect(() => {
    setConnected(isConnected);
  }, [isConnected, setConnected]);

  const [sidebarOpen, setSidebarOpen] = useState(true)
  const [showNewProjectModal, setShowNewProjectModal] = useState(false)

  // Sincroniza a classe 'dark' do body com o estado do store
  useEffect(() => {
    const themeMeta = document.getElementById("theme-meta")
    if (state.isDarkMode) {
      document.body.classList.add("dark")
      themeMeta?.setAttribute("content", "#202c33")
    } else {
      document.body.classList.remove("dark")
      themeMeta?.setAttribute("content", "#128C7E")
    }
  }, [state.isDarkMode])

  const activeProject = state.projects.find((p) => p.id === state.activeProjectId)
  const currentMessages = state.activeProjectId ? state.messages[state.activeProjectId] || [] : []

  const handleSendMessage = (text: string) => {
    if (state.activeProjectId) {
      addMessage(state.activeProjectId, {
        type: MessageType.USER,
        content: text,
        timestamp: new Date(),
      })
      processMessage(state.activeProjectId, text)
    }
  }

  return (
    <div className="flex h-screen w-screen overflow-hidden antialiased bg-wa-bg text-wa transition-colors duration-300 relative">
      <div className="absolute inset-0 opacity-[0.02] dark:opacity-[0.05] pointer-events-none">
        <div
          className="absolute inset-0"
          style={{
            backgroundImage: `radial-gradient(circle at 2px 2px, currentColor 1px, transparent 1px)`,
            backgroundSize: "24px 24px",
          }}
        />
      </div>

      {!state.isConnected && (
        <div className="fixed top-0 left-0 w-full bg-gradient-to-r from-red-500 to-red-600 text-white text-[10px] py-1.5 px-4 z-[100] flex justify-center items-center gap-2 font-bold uppercase shadow-lg">
          <WifiOff className="w-3 h-3" /> Sem Internet
        </div>
      )}

      <div
        className={`${sidebarOpen ? "flex" : "hidden"} md:flex fixed md:relative z-40 h-full w-full md:w-80 shadow-2xl`}
      >
        <Sidebar
          projects={state.projects}
          activeId={state.activeProjectId}
          onProjectSelect={(id) => {
            setActiveProject(id)
            if (window.innerWidth < 768) setSidebarOpen(false)
          }}
          onNewProjectClick={() => setShowNewProjectModal(true)}
        />
        <div className="md:hidden flex-1 bg-black/40 backdrop-blur-sm" onClick={() => setSidebarOpen(false)}></div>
      </div>

      <main className="flex flex-col flex-1 h-full min-w-0 relative bg-wa-bg z-10">
        <Header
          project={activeProject}
          isConnected={state.isConnected}
          isLocalEngineOnline={state.isLocalEngineOnline}
          isDarkMode={state.isDarkMode}
          onMenuClick={() => setSidebarOpen(true)}
          onLogToggle={toggleCommandLog}
          onHandoverToggle={toggleHandover}
          onThemeToggle={toggleDarkMode}
          showLog={state.showCommandLog}
        />

        <div className="flex-1 flex overflow-hidden relative">
          {!state.isLocalEngineOnline && activeProject && (
            <div className="absolute top-0 left-0 w-full glass-effect bg-orange-500/10 border-b border-orange-500/30 px-4 py-2 z-20 flex items-center gap-2 text-[11px] text-orange-600 dark:text-orange-400 font-medium backdrop-blur-xl">
              <AlertCircle className="w-4 h-4" />O motor local do Ricardo não foi detectado no seu computador.
            </div>
          )}

          {activeProject ? (
            <>
              <div className="flex-1 flex flex-col h-full relative">
                <MessageList messages={currentMessages} isTyping={state.isTyping} onActionClick={setPreviewFile} />
                <ChatInput onSend={handleSendMessage} disabled={state.isTyping} />
              </div>
              {state.showCommandLog && (
                <CommandLog
                  messages={currentMessages}
                  onActionClick={setPreviewFile}
                  insight={state.technicalInsight}
                  isAnalyzing={state.isAnalyzing}
                  onSuggestionClick={handleSendMessage}
                />
              )}
            </>
          ) : (
            <div className="flex-1 flex flex-col items-center justify-center p-8 text-center relative">
              <div className="absolute inset-0 bg-gradient-to-br from-primary/5 via-transparent to-accent/5 pointer-events-none" />
              <div className="relative z-10 space-y-6">
                <div className="w-32 h-32 mx-auto bg-gradient-to-br from-primary/20 to-accent/20 rounded-3xl flex items-center justify-center backdrop-blur-sm">
                  <Sparkles className="w-16 h-16 text-primary" />
                </div>
                <div>
                  <h2 className="text-3xl font-bold gradient-text mb-2">Bem-vindo ao Ricardo Agent</h2>
                  <p className="text-sm text-wa-text-secondary max-w-md mx-auto">
                    Selecione ou crie um projeto para começar a trabalhar com IA
                  </p>
                </div>
                <button
                  onClick={() => setShowNewProjectModal(true)}
                  className="group relative px-8 py-3 bg-gradient-to-br from-primary to-accent text-white font-bold rounded-xl shadow-xl hover:shadow-2xl hover:scale-105 active:scale-95 transition-all overflow-hidden"
                >
                  <div className="absolute inset-0 bg-white/20 opacity-0 group-hover:opacity-100 transition-opacity" />
                  <span className="relative z-10">Iniciar Novo Projeto</span>
                  <Sparkles className="w-4 h-4 inline ml-2 animate-pulse" />
                </button>
              </div>
            </div>
          )}
        </div>
      </main>

      {state.previewFile && <FilePreview action={state.previewFile} onClose={() => setPreviewFile(null)} />}
      {state.showHandover && activeProject && (
        <HandoverModal messages={currentMessages} projectName={activeProject.name} onClose={toggleHandover} />
      )}
      {showNewProjectModal && (
        <NewProjectModal onClose={() => setShowNewProjectModal(false)} onCreate={createProject} />
      )}
    </div>
  )
}

export default App
