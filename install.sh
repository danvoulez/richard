#!/bin/bash

# Script de Instalação - Ricardo Agent
# Backend (Rust) + PWA (React)

set -e

echo "🚀 Instalando Ricardo Agent..."
echo ""

# Cores
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 1. Verificar pré-requisitos
echo "📋 Verificando pré-requisitos..."
command -v cargo >/dev/null 2>&1 || { echo "❌ Cargo não encontrado. Instale Rust: https://rustup.rs/"; exit 1; }
command -v pnpm >/dev/null 2>&1 || { echo "❌ pnpm não encontrado. Instale: npm install -g pnpm"; exit 1; }
command -v psql >/dev/null 2>&1 || { echo "❌ PostgreSQL não encontrado. Instale PostgreSQL."; exit 1; }
command -v python3 >/dev/null 2>&1 || { echo "❌ Python3 não encontrado."; exit 1; }
echo -e "${GREEN}✅ Pré-requisitos OK${NC}"
echo ""

# 2. Configurar banco de dados
echo "🗄️  Configurando banco de dados..."
if psql -d postgres -c "SELECT 1 FROM pg_database WHERE datname='ricardo_ledger'" | grep -q 1; then
    echo -e "${YELLOW}⚠️  Banco ricardo_ledger já existe${NC}"
else
    psql -d postgres -c "CREATE DATABASE ricardo_ledger;" || {
        echo "❌ Erro ao criar banco. Verifique suas credenciais PostgreSQL."
        echo "   Tente: psql -d postgres -c \"CREATE DATABASE ricardo_ledger;\""
        exit 1
    }
    echo -e "${GREEN}✅ Banco criado${NC}"
fi

# Executar schema
psql -d ricardo_ledger -f db/schema.sql > /dev/null 2>&1 || {
    echo "❌ Erro ao executar schema. Verifique: psql -d ricardo_ledger -f db/schema.sql"
    exit 1
}
echo -e "${GREEN}✅ Schema executado${NC}"
echo ""

# 3. Gerar chaves do agente
echo "🔑 Gerando chaves do agente..."
if [ ! -f .env ] || ! grep -q "APP_RICARDO__PRIVATE_KEY_HEX" .env; then
    KEY_OUTPUT=$(python3 scripts/generate_key.py 2>&1)
    KEY=$(echo "$KEY_OUTPUT" | grep "Chave (hex):" | awk '{print $3}')
    if [ -z "$KEY" ]; then
        echo "❌ Erro ao gerar chave"
        exit 1
    fi
    echo -e "${GREEN}✅ Chave gerada: ${KEY:0:20}...${NC}"
    echo ""
    echo "⚠️  Adicione ao .env:"
    echo "   APP_RICARDO__PRIVATE_KEY_HEX=$KEY"
    echo ""
else
    echo -e "${YELLOW}⚠️  Chave já existe no .env${NC}"
fi

# 4. Criar workspace
echo "📁 Criando workspace..."
mkdir -p workspace
echo -e "${GREEN}✅ Workspace criado${NC}"
echo ""

# 5. Compilar backend
echo "🦀 Compilando backend (isso pode demorar alguns minutos)..."
cargo build --release || {
    echo "❌ Erro ao compilar backend"
    exit 1
}
echo -e "${GREEN}✅ Backend compilado${NC}"
echo ""

# 6. Instalar dependências do PWA
echo "📱 Instalando dependências do PWA..."
cd ricardoagentpwa
pnpm install || {
    echo "❌ Erro ao instalar dependências do PWA"
    exit 1
}
echo -e "${GREEN}✅ PWA instalado${NC}"
cd ..
echo ""

# 7. Verificar .env
echo "⚙️  Verificando configuração..."
if [ ! -f .env ]; then
    echo "❌ Arquivo .env não encontrado!"
    echo "   Copie .env.example para .env e configure:"
    echo "   cp .env.example .env"
    exit 1
fi

if ! grep -q "APP_DATABASE__URL" .env; then
    echo "⚠️  APP_DATABASE__URL não encontrado no .env"
    echo "   Configure a URL do banco de dados"
fi

if ! grep -q "APP_ANTHROPIC__API_KEY" .env; then
    echo "⚠️  APP_ANTHROPIC__API_KEY não encontrado no .env"
    echo "   Configure a chave da API Anthropic"
fi

echo ""
echo -e "${GREEN}✅ Instalação concluída!${NC}"
echo ""
echo "📝 Próximos passos:"
echo ""
echo "1. Configure o .env com suas chaves API"
echo "2. Inicie o backend:"
echo "   cargo run --release"
echo ""
echo "3. Em outro terminal, inicie o PWA:"
echo "   cd ricardoagentpwa && pnpm dev"
echo ""
echo "4. Abra no navegador: http://localhost:5173"
echo ""

