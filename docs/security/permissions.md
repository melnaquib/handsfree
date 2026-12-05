# Permissions

Status: draft

| Action | Default | Needs confirm | Logged |
|---|---|---|---|
| Read screen | deny | yes | yes |
| Click / type | deny | yes | yes |
| Launch app | deny | yes | yes |
| File delete | deny | always | yes |
| Set clipboard / paste | deny | yes | yes (length only) |

Rules:
- The clipboard steps (`clipboard_copy`, `clipboard_paste`) can put a secret or a command where another program reads it. The approval text shows the length of the text, never the text, and neither the log nor an error contains it. There is no step that reads the clipboard.
- Default deny. User grants per session or per app.
- Kill switch stops all actions immediately.
