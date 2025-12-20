# 🖥️ Terminal Interativo do Ricardo

O Ricardo agora tem um **terminal interativo dedicado** onde ele executa comandos, mantém estado e histórico.

## ✨ Features

### 1. Estado Persistente
- **Working Directory**: O terminal mantém o diretório atual entre comandos
- **Histórico**: Últimos 100 comandos são mantidos em memória
- **Contexto**: Cada comando executa no contexto do diretório atual

### 2. Execução de Comandos
- Stream de output em tempo real (stdout e stderr)
- Captura de exit codes
- Registro automático no UBL
- Validação de comandos permitidos

### 3. Navegação
- `change_directory(path)`: Muda o working directory
- Comandos subsequentes executam no novo diretório
- Validação de path traversal (não pode sair do sandbox)

## 🔧 Como Funciona

### Estrutura

```rust
RicardoTerminal {
    sandbox: Arc<Sandbox>,           // Workspace do projeto
    ledger: Arc<LedgerService>,      // Para registrar ações
    working_dir: Arc<Mutex<PathBuf>>, // Diretório atual (thread-safe)
    command_history: VecDeque<String>, // Histórico de comandos
}
```

### Fluxo de Execução

1. **Ricardo recebe comando** via Function Calling
2. **Terminal valida** comando (whitelist)
3. **Executa** no working directory atual
4. **Captura output** em tempo real (stdout + stderr)
5. **Registra no UBL** automaticamente
6. **Retorna resultado** para o Ricardo

### Exemplo de Uso

```rust
// Ricardo executa:
terminal.run_command("cargo check")
// → Executa em ./ (raiz do projeto)

terminal.change_directory("src")
// → Muda para ./src

terminal.run_command("ls")
// → Executa em ./src (não mais na raiz!)
```

## 🛠️ Ferramentas Disponíveis

### `run_command(command: string)`
Executa um comando no terminal interativo.

**Exemplo:**
```json
{
  "tool": "run_command",
  "params": {
    "command": "cargo check --message-format=json"
  }
}
```

**Características:**
- Mantém working directory entre comandos
- Stream de output em tempo real
- Registra automaticamente no ledger

### `change_directory(path: string)`
Muda o working directory do terminal.

**Exemplo:**
```json
{
  "tool": "change_directory",
  "params": {
    "path": "src/domain"
  }
}
```

**Validações:**
- Path traversal bloqueado (`..` não permitido)
- Deve estar dentro do sandbox
- Caminho relativo ao workspace root

## 📊 Registro no UBL

Cada comando executado é registrado automaticamente:

```json
{
  "event_type": "CMD_EXECUTED",
  "payload": {
    "command": "cargo check",
    "stdout": "...",
    "stderr": "...",
    "exit_code": 0,
    "success": true,
    "working_dir": "src/domain"
  }
}
```

## 🔒 Segurança

- **Whitelist de comandos**: Apenas comandos permitidos podem ser executados
- **Path validation**: Não pode sair do sandbox
- **Sandbox isolation**: Todos os comandos executam dentro do workspace
- **Audit trail**: Tudo é registrado no UBL

## 🎯 Benefícios

1. **Contexto Persistente**: Ricardo "lembra" onde está trabalhando
2. **Workflow Natural**: Pode navegar e executar comandos como um desenvolvedor
3. **Histórico**: Pode referenciar comandos anteriores
4. **Debugging**: Fácil rastrear o que foi executado e onde

## 🚀 Próximos Passos

- [ ] Stream de output via WebSocket em tempo real
- [ ] Terminal visual no PWA/extensão
- [ ] Autocomplete de comandos baseado no histórico
- [ ] Variáveis de ambiente persistentes
- [ ] Suporte a pipes e redirecionamento

