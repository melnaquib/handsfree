# Data model: Settings

| Group | Fields (defaults) |
|---|---|
| mcp | stdio=true; http.enabled=true; http.port=54321 |
| logs | folder=<config dir>/logs |
| screenshots | enabled=true; folder=<config dir>/recordings; interval_secs=5 |
| permissions | expire=never (never, each_session, instantly, after_time); expire_after=0 seconds |
| run | remember_permissions_across_sessions=false; pause_on_user_activity=true; default_op_delay_ms=100 |
| llm | enabled=false; endpoint=""; model=""; api_key_env="" |
| jev | enabled=true; endpoint=""; model=""; api_key_env="" |

Validation: http.port 1..=65535; `after_time` needs expire_after > 0; `api_key_env` empty or `[A-Za-z_][A-Za-z0-9_]*`; interval_secs > 0.
Errors: `SettingsError::{Load{path,message}, Save{path,message}, Invalid{setting,reason}}`.
