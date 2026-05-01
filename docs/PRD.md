# Mucaa’s Toys PRD — Native DevUtils-style Developer Toolbox

## 1. Product summary

**Product name:** Mucaa’s Toys  
**Platform:** macOS first, then Windows/Linux  
**Implementation:** Rust-native desktop app using `iced`; no Electron, no Chromium, no WebView.  
**Inspiration:** DevUtils’ developer toolbox model, macOS utility polish, smart clipboard/tool detection, and compact native UI.

Mucaa’s Toys is a fast native developer utility app for formatting, converting, inspecting, generating, and debugging everyday developer data from one polished desktop workspace.

## 2. Goals

### Primary goals

- Provide a polished native desktop toolbox similar to DevUtils.
- Make high-frequency developer transformations feel instant and one-click.
- Make common dev tasks one paste + one click away.
- Offer smart detection: infer likely tools from pasted content.
- Feel like a desktop utility, not a website in a shell.

### Non-goals for MVP

- No cloud sync.
- No telemetry.
- No account system.
- No plugin marketplace in MVP.
- No AI/network-dependent transformations in MVP.
- No full CyberChef recipe graph yet.

## 3. Target users

### Primary user

Developers who often need to:

- Format/validate JSON, YAML, XML, SQL, or code snippets.
- Decode JWTs, Base64, URLs, HTML entities.
- Generate UUIDs, hashes, random strings, test data.
- Convert timestamps and data formats.
- Inspect strings, regexes, certificates, QR codes.

### User pains

- Pasting private tokens/logs into online tools is risky.
- Browser tools are fragmented and ad-heavy.
- CLI tools are powerful but slower for one-off visual inspection.
- Existing native tools may be macOS-only or not customizable enough.

## 4. Product principles

1. **Local-first privacy**
   - Transformations must not leave the machine.
   - Any future network/AI feature must be explicit and opt-in.

2. **Native feel**
   - Rust-native GUI.
   - Native packaging and OS integrations.
   - Keyboard shortcuts, menu bar/tray support later.

3. **Fast path UX**
   - Open app.
   - Paste input.
   - Suggested tools appear immediately.
   - Run and copy result quickly.

4. **Toolbox clarity**
   - Tools grouped by task category.
   - Each tool has a concise explanation and example.
   - Errors are human-readable.

5. **Polished but dense**
   - DevUtils-like practical density.
   - Raycast-like dark chrome, clean hierarchy, subtle depth.

## 5. Competitive reference

### DevUtils reference qualities to emulate

- “All-in-one Toolbox for Developers” positioning.
- Offline/private transformations.
- Menu/status-bar utility feel.
- Smart detection based on clipboard/input.
- Grouped tools:
  - Formatters / converters
  - Encoders / decoders
  - Inspectors / debuggers
  - Generators
- Fast and beautiful native app feel.

### Differentiation

- Rust-native, cross-platform native UI rather than macOS-only.
- Project identity: Mucaa’s Toys — warmer, more personal, playful naming.
- Future path toward workflow/recipe chaining while preserving simple one-tool UX.

## 6. MVP scope

### MVP tool inventory

#### Format / Convert

- JSON Formatter / Validator
- YAML → JSON
- JSON → YAML
- String Case Converter
- Line Sort / Dedupe

#### Encode / Decode

- Base64 Encode
- Base64 Decode
- URL Encode
- URL Decode
- HTML Entity Encode
- HTML Entity Decode

#### Inspect / Debug

- JWT Debugger
- Unix Time Converter
- RegExp Tester
- Text Diff Checker
- Cron Job Parser Lite

#### Generate

- Hash Generator: MD5, SHA1, SHA256
- UUID / ULID Generator

### MVP smart detection

Given current input, show suggested tools:

- JSON-looking input → JSON Formatter, JSON → YAML, JWT if 3 dot-separated segments.
- YAML-looking input → YAML → JSON.
- Base64-looking input → Base64 Decode.
- URL or `%xx` encoded input → URL Decode / URL Encode.
- 10- or 13-digit timestamp → Unix Time Converter.
- JWT-looking input → JWT Debugger.
- Multi-line text → Text Diff, Line Sort / Dedupe.
- Regex-style first line + text → RegExp Tester.

### MVP UI requirements

- App title: **Mucaa’s Toys**.
- Dark native utility chrome.
- Left sidebar with categories and tool list.
- Main panel with:
  - Tool title and description.
  - Smart detection strip.
  - Input editor.
  - Output/result panel.
  - Primary action button.
  - Clear action.
  - Status text.
- Visible “native / fast desktop” product cue; privacy can remain a secondary detail, not the headline.
- Compact card/badge styling similar to DevUtils/Raycast.

## 7. User stories

### JSON formatting

As a developer, I paste JSON and click Run so I can see pretty JSON or a useful validation error.

Acceptance criteria:

- Valid JSON produces pretty-printed JSON.
- Invalid JSON shows a parse error.
- Core tools work without requiring an account, browser tab, or external web utility.

### JWT debugging

As a developer, I paste a JWT so I can inspect header and payload quickly.

Acceptance criteria:

- JWT with three segments decodes header and payload.
- Header/payload JSON is pretty-printed when possible.
- Signature is displayed as present but not verified.
- Invalid JWT gives a useful error.

### Text diff

As a developer, I paste two text blocks separated by `---` so I can see changed lines.

Acceptance criteria:

- Lines only in left are marked `-`.
- Lines only in right are marked `+`.
- Equal lines are marked with a space.
- Missing separator explains expected format.

### Line sort/dedupe

As a developer, I paste a list and run sort/dedupe so I can clean it quickly.

Acceptance criteria:

- Blank lines ignored.
- Duplicates removed.
- Output sorted lexicographically.

### Smart detection

As a developer, I paste content and see likely tools, reducing search friction.

Acceptance criteria:

- Current input produces a short suggested-tools line.
- Suggestions update after input edits.
- Suggestions never block manual tool selection.

## 8. Future roadmap

### V0.2 native macOS polish

- Global shortcut.
- Menu bar icon.
- Clipboard read button / optional watcher.
- Copy output button.
- Open with selected clipboard content.
- `.app` packaging with icon.

### V0.3 more DevUtils coverage

- Markdown Preview.
- Certificate Decoder.
- Color Converter.
- QR Code Generator/Reader.
- JSON ⇄ CSV.
- Query String ⇄ JSON.
- cURL to Code.

### V0.4 workflows

- Multi-step recipe pipeline.
- Saved favorite tools.
- Recent inputs/results, locally stored.
- Custom snippets/templates.

## 9. Technical architecture

### Current stack

- Rust 2021
- `iced` for native GUI
- `serde_json`, `serde_yaml` for structured data
- `base64`, `urlencoding`, `regex`, hash crates, `uuid`, `ulid`, `chrono`

### Code organization target

- `src/main.rs`: UI shell and event handling.
- `src/tools.rs`: pure transformation functions and smart detection.
- Unit tests in `src/tools.rs`.
- Docs under `docs/`.

### Testing strategy

- Unit tests for every pure transformation.
- `cargo test` for behavior verification.
- `cargo check` for compile validation.
- Manual screenshot verification after UI changes.

## 10. Success metrics

For MVP:

- App launches natively on macOS.
- `cargo test` and `cargo check` pass.
- At least 15 useful native desktop tools implemented.
- Main UI resembles a polished DevUtils-style utility toolbox.
- User can complete JSON, JWT, Base64, URL, timestamp, regex, diff, and hash workflows without leaving the app.

## 11. Open questions

- Should the first packaged distribution be macOS `.app`/DMG only, or also Windows/Linux from the start?
- Should clipboard smart detection be automatic or require a “Read Clipboard” button for privacy clarity?
- Should Mucaa’s branding include a pet/toy visual mascot, or stay strictly developer-tool professional?
