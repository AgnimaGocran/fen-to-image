# FenToImage

Generate a chessboard image from a FEN string and copy it to the system clipboard.

## What it does

Takes a FEN string, renders a PNG board with proper piece graphics, and copies it directly to the clipboard — no temp files, no external clipboard tools.

## Usage

```bash
# Direct CLI
fen-to-image "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1" 400

# Via custom protocol (used by LiChess userscript)
xdg-open "fen://rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR%20w%20KQkq%20-%200%201"
```

## Build

```bash
cargo build --release
cp target/release/fen-to-image ~/.local/bin/
```

## Desktop integration

```bash
cp desktop/fen-to-image.desktop ~/.local/share/applications/
xdg-mime default fen-to-image.desktop x-scheme-handler/fen
update-desktop-database ~/.local/share/applications/
```

## LiChess userscript

Install `userscripts/lichess-copy.user.js` in Tampermonkey. Adds a copy button next to the analysis controls.

## License

MIT
