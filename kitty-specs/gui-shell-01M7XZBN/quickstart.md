# Quickstart

```bash
cargo run -p handsfree                       # window with a Quit menu on a desktop; warning only without a display
printf '[gui]\nenabled = false\n' > /tmp/hf.toml; HANDSFREE_CONFIG=/tmp/hf.toml cargo run -p handsfree   # no GUI
make quality-gate
```
