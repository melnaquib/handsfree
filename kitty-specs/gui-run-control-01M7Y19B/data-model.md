# Data model

- `RunState { Idle, Recording, Paused }`
- `transition(state, MenuAction) -> Option<RunState>`
- `trait RunControl { fn record; fn pause; fn stop }` returning `Result<(), String>`
- `MenuAction::{Record, Pause, Stop}`
