# Data model

- `Settings.gui: Gui { enabled: bool = true }`
- `GuiOutcome { Detached, Closed }`: Detached = hook returned (placeholder or non-blocking); Closed = user quit the GUI.
- `MenuAction` (non_exhaustive): `Quit`. Later tickets add Settings, About, Help, Record, Pause, Stop.
- `MenuItem { label, action }`; `menu_items()` is the single list used by egui and the future tray.
