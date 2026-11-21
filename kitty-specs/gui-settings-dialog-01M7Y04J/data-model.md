# Data model
- `SettingsDialog { draft: Settings, logs_folder: String, shots_folder: String, path: PathBuf, error: Option<String> }`
- `DialogEvent { None, Saved(Settings), Cancelled }`
- `MenuAction::Settings` (opens the dialog)
