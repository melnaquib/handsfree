# GUI theming

Status: draft

Library: [egui-elegance](https://github.com/matrix-research-inc/egui-elegance) 0.21 (egui 0.37).

## Rules
- Each window installs the theme at the start of every frame (`app.rs`, `theme`): `Theme::frost()` for a light system and `Theme::slate()` for a dark one. The window follows the system setting; there is no switch in the app.
- No hardcoded colors in `hf-gui`. Use the theme's widgets (`Button`, `Card`, `TabBar`, `Switch`, `Select`, `TextInput`, `Callout`) and egui's own for the rest (`DragValue`, labels).
- Layout: a window has a tab bar when it has more than about eight settings; each tab is a few cards; a card is a titled group of rows.
- A row is a label on the left and its control on the right (switches, numbers). A text field or a select has its label above it and takes the card's width.
- The buttons sit in a bar at the bottom, right-aligned: Cancel, Reset, Apply, Save. Save is the one filled button. The note about when changes apply sits above the bar.
- The About window is centered: icon, name, tagline, version, licence, link, Close.
- Message dialogs are native (`rfd`), so they follow the desktop and are not themed here.
