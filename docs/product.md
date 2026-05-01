# Mucaa’s Toys product direction

## Positioning

A fast native developer toolbox for people who repeatedly jump between browser utilities, scripts, and one-off terminals for common transformations.

The product name is **Mucaa’s Toys**. `mucaa` is the user’s pet’s name.

## Principles

1. **Native, not browser-shell**
   - No Electron.
   - No Tauri/WebView for the core app.
   - Prefer Rust-native UI and OS integrations.

2. **Offline by default**
   - Every core tool feels instant and works directly in the desktop app.
   - No telemetry in the MVP.
   - No remote API calls for transformations.

3. **Fast path first**
   - Paste input.
   - App detects likely tools.
   - One shortcut to transform/copy result.

4. **Polished utility UI**
   - DevUtils-like clear tool categories.
   - Raycast-like dark chrome and command-palette feel.
   - Dense but calm interface.

## Initial information architecture

- Formatter
  - JSON
  - YAML ⇄ JSON
- Encoder / Decoder
  - Base64
  - URL
- Generator
  - Hash
  - UUID / ULID
- Inspector
  - Unix timestamp
  - Regex tester

## Later native integrations

### macOS

- Menu bar icon
- Global shortcut
- Clipboard watcher with explicit permission/on-off toggle
- Services / Shortcuts integration
- `.app` bundle and DMG packaging

### Windows

- System tray
- Global hotkey
- MSI installer

### Linux

- AppIndicator/system tray where available
- AppImage / deb packaging
