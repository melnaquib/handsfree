# Quickstart

```bash
HANDSFREE_CONFIG=/tmp/hf.toml cargo run -p handsfree   # writes /tmp/hf.toml with defaults
printf '[mcp.http]\nport = 54400\n' > /tmp/hf.toml      # partial file, other keys default
printf '[mcp]\nbogus = 1\n' > /tmp/hf.toml              # exits 1 naming `bogus`
make quality-gate
```
