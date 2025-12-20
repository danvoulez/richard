-- Habilitar extensões
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Enumeração de Atores
CREATE TYPE actor_role AS ENUM ('USER', 'AGENT', 'SYSTEM');

-- Enumeração de Eventos
CREATE TYPE event_type AS ENUM (
    'MESSAGE_SENT',   -- Chat
    'CODE_READ',      -- Agente leu um arquivo
    'CODE_CHANGED',   -- Agente escreveu num arquivo
    'CMD_EXECUTED',   -- Resultado de terminal
    'HANDOVER',       -- Resumo de memória
    'ERROR'           -- Falhas sistêmicas
);

-- Tabela Mestra: Universal Business Ledger
CREATE TABLE events (
    sequence_id BIGSERIAL PRIMARY KEY,
    
    -- Metadados do Evento
    project_id VARCHAR(100) NOT NULL,
    actor_id UUID NOT NULL,
    role actor_role NOT NULL,
    event_type event_type NOT NULL,
    
    -- Conteúdo (Schema-less dentro do JSONB)
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    
    -- Auditoria
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    -- Criptografia LogLine
    prev_hash CHAR(64) NOT NULL, -- Blake3 Hex Output
    curr_hash CHAR(64) NOT NULL, -- Blake3 Hex Output
    signature TEXT NOT NULL,     -- Ed25519 Signature
    
    -- Garante integridade referencial lógica
    CONSTRAINT ensure_seq_positive CHECK (sequence_id > 0)
);

-- Índices para performance do Context Window
CREATE INDEX idx_events_project_lookup ON events (project_id, sequence_id DESC);
CREATE INDEX idx_events_timestamp ON events (created_at DESC);
CREATE INDEX idx_events_type ON events (event_type);
CREATE INDEX idx_events_actor ON events (actor_id);

-- TRIGGER DE SEGURANÇA: Impedir Updates ou Deletes
-- Isso garante que nem mesmo um bug no código Rust possa apagar histórico.
CREATE OR REPLACE FUNCTION prevent_modification()
RETURNS TRIGGER AS $$
BEGIN
    RAISE EXCEPTION 'LogLine Violation: UBL is Append-Only. Actions cannot be undone.';
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_events_immutable
BEFORE UPDATE OR DELETE ON events
FOR EACH ROW EXECUTE FUNCTION prevent_modification();

-- Comentários para documentação
COMMENT ON TABLE events IS 'Universal Business Ledger - Registro imutável de todos os eventos do sistema';
COMMENT ON COLUMN events.sequence_id IS 'ID sequencial único e imutável';
COMMENT ON COLUMN events.prev_hash IS 'Hash Blake3 do evento anterior na cadeia';
COMMENT ON COLUMN events.curr_hash IS 'Hash Blake3 deste evento';
COMMENT ON COLUMN events.signature IS 'Assinatura Ed25519 do agente registrador';

