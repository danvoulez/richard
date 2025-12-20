"use client"

import type React from "react"
import { useState } from "react"
import { Smile, Paperclip, Send, Sparkles } from "lucide-react"

interface ChatInputProps {
  onSend: (text: string) => void
  disabled?: boolean
}

export const ChatInput: React.FC<ChatInputProps> = ({ onSend, disabled }) => {
  const [value, setValue] = useState("")

  const handleKeyPress = (e: React.KeyboardEvent) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault()
      handleSend()
    }
  }

  const handleSend = () => {
    if (value.trim() && !disabled) {
      onSend(value)
      setValue("")
    }
  }

  return (
    <div className="glass-effect p-3 md:p-4 flex items-center gap-3 shrink-0 border-t border-wa-border/50 backdrop-blur-xl">
      <div className="flex gap-2 text-wa-text-secondary">
        <button 
          onClick={() => {
            // Emoji picker - placeholder para funcionalidade futura
            // TODO: Implementar emoji picker
          }}
          className="p-2 rounded-lg hover:bg-primary/10 hover:text-primary transition-all disabled:opacity-50 disabled:cursor-not-allowed"
          title="Emojis"
          disabled={disabled}
        >
          <Smile className="w-5 h-5" />
        </button>
        <button 
          onClick={() => {
            // Anexar arquivo - placeholder para funcionalidade futura
            // TODO: Implementar upload de arquivos
          }}
          className="p-2 rounded-lg hover:bg-primary/10 hover:text-primary transition-all disabled:opacity-50 disabled:cursor-not-allowed"
          title="Anexar arquivo"
          disabled={disabled}
        >
          <Paperclip className="w-5 h-5 rotate-45" />
        </button>
      </div>

      <div className="flex-1 bg-wa-agent/50 backdrop-blur-sm rounded-2xl px-4 py-2.5 shadow-inner border border-wa-border/30 transition-all focus-within:border-primary/50 focus-within:shadow-lg focus-within:ring-2 focus-within:ring-primary/20">
        <textarea
          value={value}
          onChange={(e) => setValue(e.target.value)}
          onKeyDown={handleKeyPress}
          placeholder="Digite uma mensagem..."
          rows={1}
          className="w-full bg-transparent outline-none text-sm md:text-base resize-none max-h-32 text-wa placeholder:text-wa-text-secondary/60"
          disabled={disabled}
        />
      </div>

      <button
        onClick={handleSend}
        disabled={!value.trim() || disabled}
        className={`relative w-12 h-12 rounded-full bg-gradient-to-br from-primary to-accent text-white flex items-center justify-center shadow-lg transition-all overflow-hidden group ${
          !value.trim() ? "opacity-50 scale-90" : "hover:scale-105 hover:shadow-xl active:scale-95"
        }`}
      >
        <div className="absolute inset-0 bg-white/20 opacity-0 group-hover:opacity-100 transition-opacity" />
        <Send className="w-5 h-5 ml-0.5 relative z-10" />
        {value.trim() && <Sparkles className="w-3 h-3 absolute top-1 right-1 animate-pulse" />}
      </button>
    </div>
  )
}
