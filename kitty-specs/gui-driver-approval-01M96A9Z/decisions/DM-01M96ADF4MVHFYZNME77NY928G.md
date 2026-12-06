# Decision Moment `01M96ADF4MVHFYZNME77NY928G`

- **Mission:** `gui-driver-approval-01M96A9Z`
- **Origin flow:** `specify`
- **Slot key:** `specify.approval.install_point`
- **Input key:** `install_point`
- **Status:** `resolved`
- **Created:** `2026-12-06T18:38:45.396795+00:00`
- **Resolved:** `2026-12-06T18:38:47.162682+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Where does the app install the dialogs?

## Options

_(none)_

## Final answer

In EguiGui::start in the handsfree crate, before hf_gui::run; handsfree gets a path dependency on hf-driver.

## Rationale

Only the GUI build has dialogs; GUI disabled means denied. Path dependency on an own crate, not a new third-party crate.

## Change log

- `2026-12-06T18:38:45.396795+00:00` — opened
- `2026-12-06T18:38:47.162682+00:00` — resolved (final_answer="In EguiGui::start in the handsfree crate, before hf_gui::run; handsfree gets a path dependency on hf-driver.")
