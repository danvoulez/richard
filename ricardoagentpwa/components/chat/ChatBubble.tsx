"use client"

import type React from "react"
import { type Message, MessageType, ActionType, type AgentAction } from "../../types"
import { Eye, Edit3, Terminal, AlertCircle, Check, CheckCheck, Sparkles } from "lucide-react"

interface ChatBubbleProps {
  message: Message
  onActionClick?: (action: AgentAction) => void
}

export const ChatBubble: React.FC<ChatBubbleProps> = ({ message, onActionClick }) => {
  if (message.type === MessageType.SYSTEM) {
    return (
      <div className="flex justify-center my-4 animate-in zoom-in-95">
        <span className="glass-effect text-wa-text-secondary text-[10px] uppercase tracking-wider font-bold px-4 py-1.5 rounded-full shadow-lg">
          {message.content || ""}
        </span>
      </div>
    )
  }

  if (message.type === MessageType.ACTION) {
    return (
      <div className="flex flex-col gap-2 my-3 max-w-[85%] mx-auto animate-in fade-in slide-in-from-bottom-2">
        {message.actions?.map((action, idx) => (
          <div
            key={idx}
            onClick={() => onActionClick?.(action)}
            className="group relative flex items-center gap-3 glass-effect p-3 rounded-xl text-xs text-wa shadow-lg hover:shadow-xl hover:scale-[1.02] cursor-pointer transition-all duration-300 overflow-hidden"
          >
            <div className="absolute inset-0 bg-gradient-to-r from-primary/5 to-accent/5 opacity-0 group-hover:opacity-100 transition-opacity" />
            <div className="relative z-10 flex items-center gap-3 w-full">
              {action.type === ActionType.CODE_READ && (
                <div className="w-8 h-8 rounded-lg bg-blue-500/10 flex items-center justify-center">
                  <Eye className="w-4 h-4 text-blue-500" />
                </div>
              )}
              {action.type === ActionType.CODE_CHANGED && (
                <div className="w-8 h-8 rounded-lg bg-orange-500/10 flex items-center justify-center">
                  <Edit3 className="w-4 h-4 text-orange-500" />
                </div>
              )}
              {action.type === ActionType.CMD_EXECUTED && (
                <div className="w-8 h-8 rounded-lg bg-primary/10 flex items-center justify-center">
                  <Terminal className="w-4 h-4 text-primary" />
                </div>
              )}
              {action.type === ActionType.ERROR && (
                <div className="w-8 h-8 rounded-lg bg-red-500/10 flex items-center justify-center">
                  <AlertCircle className="w-4 h-4 text-red-500" />
                </div>
              )}
              <span className="font-semibold truncate flex-1" title={action.fileName || action.command || "Ação"}>
                {action.fileName || action.command || "Ação"}
              </span>
              <div className="w-2 h-2 rounded-full bg-primary pulse-glow shrink-0" />
            </div>
          </div>
        ))}
      </div>
    )
  }

  const isUser = message.type === MessageType.USER
  const time = new Date(message.timestamp).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })
  const safeContent = String(message.content || "")

  return (
    <div
      className={`flex w-full mb-2 animate-in ${isUser ? "justify-end slide-in-from-right-4" : "justify-start slide-in-from-left-4"}`}
    >
      <div
        className={`relative max-w-[85%] md:max-w-[70%] px-4 py-3 rounded-2xl shadow-lg backdrop-blur-sm transition-all duration-300 hover:shadow-xl ${
          isUser
            ? "bg-gradient-to-br from-primary to-accent text-white rounded-tr-sm"
            : "glass-effect text-wa rounded-tl-sm border border-wa-border/20"
        }`}
      >
        {!isUser && (
          <div className="absolute -top-1 -left-1 w-6 h-6 rounded-full bg-gradient-to-br from-primary/20 to-accent/20 backdrop-blur-sm border border-primary/30 flex items-center justify-center">
            <Sparkles className="w-3 h-3 text-primary animate-pulse" />
          </div>
        )}
        <div className="text-sm whitespace-pre-wrap leading-relaxed">
          {safeContent.split(/(```[\s\S]*?```)/g).map((part, i) => {
            if (part.startsWith("```")) {
              const code = part.replace(/```[a-z]*\n?|```/g, "")
              return (
                <pre
                  key={i}
                  className={`${isUser ? "bg-white/10" : "bg-black/5"} p-3 rounded-lg my-2 font-mono text-[11px] overflow-x-auto border ${isUser ? "border-white/20" : "border-black/10"}`}
                >
                  <code>{code}</code>
                </pre>
              )
            }
            return <span key={i}>{part}</span>
          })}
        </div>
        <div className="flex items-center justify-end gap-1.5 mt-1">
          <span className={`text-[10px] ${isUser ? "text-white/80" : "text-wa-text-secondary"}`}>{time}</span>
          {isUser && (
            <span className="text-white/90">
              {message.status === "read" ? <CheckCheck className="w-3.5 h-3.5" /> : <Check className="w-3.5 h-3.5" />}
            </span>
          )}
        </div>
      </div>
    </div>
  )
}
