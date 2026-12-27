# Majestic Poker Assistant 0.1.0 — Rust core

This is an early, offline analytical core for Texas Hold'em. It is **not yet a finished overlay** and does not read the game, capture the screen, or provide verified Majestic-specific rules.

## Included
- 5-card hand evaluator and best 5-of-7 evaluator.
- Monte Carlo equity estimate for a known hero hand, optional board, and 2–6 players.
- Basic call EV / pot-odds calculation.
- Multi-player random-hand showdown simulator.
- OCR/table-state integration boundary with a conservative confidence gate.

## Build on Windows 10/11 x64
1. Install Rust stable from https://rustup.rs/.
2. Open PowerShell in this folder.
3. Run `cargo build --release`.
4. Executable: `target\release\majestic_poker_assistant.exe`.

Or run `scripts\build_windows.bat`.

## Examples
```powershell
cargo run --release -- equity AsKh 4 QhTd4c
cargo run --release -- simulate 1000000 4
cargo run --release -- simulate 100000000 6
```
Card notation: `AsKh` = A♠ K♥; ranks `2..9,T,J,Q,K,A`; suits `s,h,d,c`.

## Important model limits
- `simulate` is a deliberately simple baseline: random cards, equal contribution, all players see showdown. It does not simulate betting rounds, folds, raises, rebuys, position, rake, or player-specific bluff frequencies.
- Equity estimates are not a guarantee of profit. Positive EV depends on realistic opponent ranges, betting behavior, and accurate game rules.
- OCR is not implemented yet. To implement it reliably, the exact Majestic poker table layout and a screenshot (with sensitive information hidden) are needed to calibrate card, pot, bet, and player regions.
- This project is an analysis aid. It does not inject into the game, read process memory, or automate clicks/bets. Check Majestic RP rules before using overlays or external assistance.
