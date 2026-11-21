# Quickstart: Main crate handsfree

```bash
cargo run -p handsfree                      # stdio on this terminal, HTTP on 127.0.0.1:54321
# HTTP check, from another terminal:
curl -s -X POST http://127.0.0.1:54321/ \
  -H 'Content-Type: application/json' -H 'Accept: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
# stdio check:
(printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'; sleep 1) | cargo run -q -p handsfree   # keep stdin open until the reply arrives
make quality-gate                           # must pass
```

Expected: both calls return the same tool list; logs appear on standard error only; closing standard input ends the process with exit code 0. A second instance exits 1 naming `127.0.0.1:54321`.

Tests drive no desktop, so they run in the quality gate.
