# handsfree

Eyes and Hands for AI to use PCs/mobile/etc. User Interface Driver MCP for  LLMs. Cross-platform, multi-vendor UI introspection and control.

Goals and non-goals

Goals:

1. Helping LLM help human; implement efficient guidance, safeguards, guidance, best practices, feeddback etc.  
2. User Interface focus; use visual UI elements first, hidden app API, IPC etc second.
3. Safe by default: read-only, allowlisted, audited, human approvals the model cannot self-approve.
4. One server. Any model. Any vendor. Observe and act on UIs.
5. Similar tool surface on every platform. Drivers differ underneath.

Non-goals:

1. Not focused on background use. Not a task scheduler
2. Not an agent. No LLM inside. The client model decides.
3. No cloud dependency. Runs local. Remote only by opt-in.
4. No bypass of OS security (UAC/UIPI, TCC, Wayland portals, FLAG_SECURE). Report limits instead.

## License

Apache-2.0 (see `LICENSE`)

## Documents

- Developer and Agents: [docs/README.md](docs/README.md)
- Contributing: [CONTRIBUTING.md](CONTRIBUTING.md)
- Tech stack: [docs/tech-stack/](docs/tech-stack/README.md)
- Decisions: [docs/adr/](docs/adr/)
- Security: [docs/security/](docs/security/)
- Backlog: [docs/backlog/](docs/backlog/)
- Brand assets: [brand/](brand/)

## Quick Start
MCP Supports stdio and https
./handsfree
cargo run -p handsfree
cargo run -p handsfree --no-gui # start process with no widgets like systray icon etc.
cargo run -p handsfree --mcp-http # start MCP over http also

### Prerequisites

1. enable access permissions as needed
2. gstreamer

## Configuration

Servers use environment variables:

```bash
RUST_LOG=info              # Logging level
MCP_HTTP_PORT=3000         # Port (or PORT)
MCP_ALLOWED_ORIGINS=*      # CORS origins
```

### Development

#### Project Structure

```
handsfree/
├── crates/ 
├── scenarios/             # Test scenarios (YAML)
├── lambda/                # Lambda deployment configs
├── Cargo.toml             # Workspace manifest
└── Makefile               # Build/test/deploy commands
```

### Testing

#### Automated Testing with mcp-tester

Install mcp-tester:

```bash
cargo install mcp-tester
```
Generate test scenarios automatically:

```bash
cargo-pmcp test --server hf-handeye --generate-scenarios
```

This will:

1. Build your server
2. Start it temporarily
3. Use mcp-tester to discover all tools and capabilities
4. Generate comprehensive test scenarios in `scenarios/hf-handeye/generated.yaml`
5. Run the scenarios and show results

#### Manual Testing

Run unit tests:

```bash
cargo test -p hf-handeye-core
```

Start server and test with curl:

```bash
cargo run -p hf-handeye-server -- --transport http --no-tray &
curl -X POST http://0.0.0.0:3000 \\
  -H "Content-Type: application/json" \\
  -H "Accept: application/json" \\
  -d '{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\",\"params\":{}}'
```

## Resources
