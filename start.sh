#!/bin/bash

# Script para iniciar Backend e PWA

set -e

GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

echo -e "${BLUE}🚀 Iniciando Ricardo Agent...${NC}"
echo ""

# Verificar se .env existe
if [ ! -f .env ]; then
    echo "❌ Arquivo .env não encontrado!"
    echo "   Configure o .env antes de iniciar"
    exit 1
fi

# Verificar se banco existe
if ! psql -d ricardo_ledger -c "SELECT 1" > /dev/null 2>&1; then
    echo "❌ Banco ricardo_ledger não encontrado!"
    echo "   Execute: ./install.sh primeiro"
    exit 1
fi

# Verificar se binário existe
if [ ! -f target/release/ricardo_engine ]; then
    echo "⚠️  Binário não encontrado. Compilando..."
    cargo build --release
fi

echo -e "${GREEN}✅ Tudo pronto!${NC}"
echo ""
echo "Iniciando em 2 terminais separados:"
echo ""
echo -e "${YELLOW}Terminal 1 - Backend:${NC}"
echo "  cd /Users/voulezvous/ProjetoVOX"
echo "  cargo run --release"
echo ""
echo -e "${YELLOW}Terminal 2 - PWA:${NC}"
echo "  cd /Users/voulezvous/ProjetoVOX/ricardoagentpwa"
echo "  pnpm dev"
echo ""
echo "Ou use: tmux new-session -d -s ricardo 'cargo run --release'"
echo ""

