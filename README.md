# Mucaa’s Toys

A native Rust desktop developer toolbox inspired by DevUtils — named after Mucaa.

## What it is

**Mucaa’s Toys** is a fast native developer utility app: format, convert, encode, decode, inspect, and generate common developer data from one polished desktop workspace.

## Tech choice

- **GUI:** [`iced`](https://iced.rs/) — native Rust cross-platform desktop UI.
- **Runtime:** Rust only; no Electron, no Chromium, no Tauri WebView.
- **Desktop-native speed:** common conversions, inspectors, and generators stay one click away.
- **Privacy as a side effect:** sensitive snippets do not need to leave the machine.
- **Target platforms:** macOS first, then Windows/Linux.

## MVP tools included

- JSON formatter / validator
- YAML ⇄ JSON converter
- Base64 encode / decode
- URL encode / decode
- Hash generator: MD5, SHA1, SHA256
- UUID / ULID generator
- Unix timestamp converter
- Regex tester

## Run

Install Rust first if needed:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then:

```bash
cd ~/Projects/mucaas-toys
cargo run
```

## Notes

This is an initial native MVP. Next steps should add:

- global shortcut / menu bar helper on macOS
- clipboard smart detection
- more tools: JWT debugger, text diff, QR code, certificate decoder
- packaging: macOS `.app` / `.dmg`, Windows installer, Linux AppImage/deb
