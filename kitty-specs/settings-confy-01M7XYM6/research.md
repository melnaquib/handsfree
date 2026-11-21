# Research: Settings with confy

- R1 Dependencies: confy and directories are rows in docs/tech-stack/README.md, so adding them is within the owner's approved stack (charter rule: new dependency needs the owner, satisfied by the stack table). Everything else is an existing workspace dependency. No `toml` crate directly.
- R2 Unknown keys: serde ignores unknown keys by default; `deny_unknown_fields` turns them into a load error naming the key, which satisfies "reported, not silently dropped" without a TOML dependency.
- R3 Folder defaults: `directories::ProjectDirs::from("", "", "handsfree")` config dir joined with `logs` and `recordings`; if no home directory exists, fall back to relative `logs` / `recordings`.
- R4 Path: `HANDSFREE_CONFIG` (full file path) overrides; otherwise `confy::get_configuration_file_path("handsfree", "settings")`.
- R5 First run: `confy::load_path` stores defaults when the file is missing; accepted and documented.
