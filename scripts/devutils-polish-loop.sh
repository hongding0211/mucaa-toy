#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="${PROJECT_DIR:-/Users/mehaa/Projects/mucaas-toys}"
LOOPS="${LOOPS:-5}"
LOG_DIR="${LOG_DIR:-/tmp/mucaas-toys/polish-loop-$(date +%Y%m%d-%H%M%S)}"
CAPTURE_SCRIPT="$HOME/.hermes/skills/software-development/native-rust-desktop-apps/scripts/capture-macos-window.sh"

mkdir -p "$LOG_DIR"
cd "$PROJECT_DIR"
source "$HOME/.cargo/env" 2>/dev/null || true

# Keep the headless Mac awake while the autonomous polish loop runs.
CAFFEINATE_SECONDS=$(( LOOPS * 2700 + 1800 ))
caffeinate -dimsu -t "$CAFFEINATE_SECONDS" &
CAFFEINATE_PID=$!
cleanup() {
  kill "$CAFFEINATE_PID" 2>/dev/null || true
  pkill -f 'mucaas-toys|cargo run' 2>/dev/null || true
}
trap cleanup EXIT

printf 'Mucaa’s Toys DevUtils polish loop\nproject=%s\nloops=%s\nlog_dir=%s\nstarted=%s\n\n' "$PROJECT_DIR" "$LOOPS" "$LOG_DIR" "$(date)" | tee "$LOG_DIR/summary.log"

for i in $(seq 1 "$LOOPS"); do
  ITER_DIR="$LOG_DIR/loop-$i"
  mkdir -p "$ITER_DIR"
  PROMPT_FILE="$ITER_DIR/prompt.md"
  RESPONSE_FILE="$ITER_DIR/agent-response.md"
  VERIFY_FILE="$ITER_DIR/verify.log"
  SCREENSHOT="$ITER_DIR/app.png"

  cat > "$PROMPT_FILE" <<PROMPT
You are working in /Users/mehaa/Projects/mucaas-toys, a Rust/Iced native macOS developer toolbox called “Mucaa’s Toys”. The product target is DevUtils parity/replication, not a generic toolbox.

User direction and constraints:
- Product/UX polish over engineering-status UI.
- Keep the full left sidebar visible; do not hide the tool catalog.
- Default workflow: paste/type input -> auto result -> copy output. Keep Run/Generate only as fallback.
- Apple classic blue #007AFF. Avoid purple/violet accent remnants.
- Support light/dark via existing Iced theme setup; be honest if runtime system theme changes are not implemented.
- Do not make “local-first” the headline.
- Project is not a git repo; do not use git diff/status as verification.
- Never leak credentials/secrets.

Current verified state before this loop:
- 51 DevUtils-style tools exist.
- Sidebar icons are refined monogram chips.
- Sidebar scrollbar/selected spacing were polished.
- Search input was softened.
- Input/Output editor panes use monospace, softer borders, and JSON formatter preserves key order via serde_json preserve_order.
- Prior verification passed: cargo fmt/test/check/build, 22 tests.

Loop $i / $LOOPS goal:
Make one substantial, product-visible DevUtils-style improvement. Prefer one of these if still missing:
1. Code-editor feel: line-number gutter, syntax-highlight-like JSON rendering for Output, clearer read-only Output chrome, invalid JSON row/column error quality.
2. Tool-specific UX parity: JSON format/minify workflow, Base64 image preview/info, QR real preview/generation, HTML/Markdown preview, certificate decoder clarity.
3. App polish: search/sidebar grid alignment, editor headers, action hierarchy, empty/error states, light/dark consistency.

Rules for this loop:
- Inspect the existing code first.
- Implement real code changes, not just notes.
- Keep UI minimal; do not add dashboards, counters, marketing copy, or noisy status panels.
- Add/update tests for pure transformation behavior if changed.
- Run: source ~/.cargo/env; cargo fmt && cargo test && cargo check && cargo build.
- Relaunch the app fresh and capture a real macOS window screenshot with:
  bash ~/.hermes/skills/software-development/native-rust-desktop-apps/scripts/capture-macos-window.sh "Mucaa" /tmp/mucaas-toys/<meaningful-name>.png
- End your response with: changed files, exact verification result, screenshot path, and honest remaining gaps.
PROMPT

  printf '\n===== LOOP %s/%s started %s =====\n' "$i" "$LOOPS" "$(date)" | tee -a "$LOG_DIR/summary.log"

  if hermes --yolo --skills native-rust-desktop-apps -z "$(cat "$PROMPT_FILE")" > "$RESPONSE_FILE" 2>&1; then
    printf 'agent_ok=1\n' | tee -a "$VERIFY_FILE"
  else
    printf 'agent_ok=0\n' | tee -a "$VERIFY_FILE"
  fi

  {
    echo '--- cargo verification ---'
    source "$HOME/.cargo/env" 2>/dev/null || true
    cargo fmt
    cargo test
    cargo check
    cargo build
    echo '--- fresh screenshot ---'
    pkill -f 'mucaas-toys|cargo run' 2>/dev/null || true
    cargo run > "$ITER_DIR/app.log" 2>&1 &
    APP_PID=$!
    sleep 3
    bash "$CAPTURE_SCRIPT" "Mucaa" "$SCREENSHOT"
    kill "$APP_PID" 2>/dev/null || true
    pkill -f 'mucaas-toys|cargo run' 2>/dev/null || true
    echo "screenshot=$SCREENSHOT"
  } >> "$VERIFY_FILE" 2>&1 || {
    printf 'verification_failed_loop=%s\n' "$i" | tee -a "$LOG_DIR/summary.log"
    # Keep going so later loops can recover.
  }

  printf 'loop=%s response=%s verify=%s screenshot=%s done=%s\n' "$i" "$RESPONSE_FILE" "$VERIFY_FILE" "$SCREENSHOT" "$(date)" | tee -a "$LOG_DIR/summary.log"
done

printf '\nAll loops finished: %s\n' "$(date)" | tee -a "$LOG_DIR/summary.log"
printf 'Logs: %s\n' "$LOG_DIR" | tee -a "$LOG_DIR/summary.log"
