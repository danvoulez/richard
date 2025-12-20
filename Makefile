.PHONY: help build run test clean setup-db generate-key

help:
	@echo "Comandos disponíveis:"
	@echo "  make build        - Compila o projeto em modo release"
	@echo "  make run          - Executa o servidor"
	@echo "  make test         - Roda os testes"
	@echo "  make clean        - Limpa arquivos de build"
	@echo "  make setup-db     - Executa o schema SQL no banco"
	@echo "  make generate-key - Gera uma nova chave Ed25519"

build:
	cargo build --release

run:
	cargo run --release

test:
	cargo test

clean:
	cargo clean

setup-db:
	@echo "Execute o schema SQL no seu banco:"
	@echo "psql -U postgres -d ricardo_ledger -f db/schema.sql"

generate-key:
	python3 scripts/generate_key.py

