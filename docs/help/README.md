# Handsfree

User Help.

## Run handsfree

Start it with `cargo run -p handsfree` (or the `handsfree` executable). There are no options or settings yet.

- **What starts:** MCP over stdio (on the terminal that launched it) and MCP over HTTP at `http://127.0.0.1:54321/`, plus the GUI start hook, which is a placeholder for now.
- **Local only:** HTTP accepts connections from this computer only.
- **Logs:** on standard error, each line with a run id. Standard output carries MCP messages only.
- **Stopping:** close stdin, or press Ctrl+C / send SIGTERM. Everything stops and the process exits with code 0. Keep stdin open until a reply arrives; closing it right after a request can drop the reply.
- **Failures:** a busy port exits with code 1 and names the address; any command-line argument exits with code 2 and names it.
