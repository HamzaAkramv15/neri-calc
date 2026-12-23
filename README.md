# neri-calc

A plain calculator and unit converter for Wayland, part of the [Neri](https://github.com/HamzaAkramv15/neri) desktop. No AI, no cloud, no currency rates.

- Big keys and a big display; type with the keyboard (digits, `+ - * / ( ) % . ^`, Enter or `=`, Backspace, Esc, Delete clears).
- Real expression parser: precedence, brackets (a missing `)` at the end closes itself), unary minus, powers, `%`, `sqrt`/`√`, `pi`, `e`. `200+10%` is 220.
- Answers are rounded to 12 decimals: `0.1+0.2` is `0.3`, `1/3*3` is `1`. Plain error text: "cannot divide by zero".
- History (click the left side of a row to reuse the expression, the right side to reuse the result). Saved privately (mode 0600) in `~/.local/state/neri/calc-history.json`; "clear" wipes it.
- Copy the result (ctrl+c, or the copy button) with `wl-copy`.
- Converter page (Tab): length, mass, temperature, data size, time; click a row to copy it.
- Colours follow the Neri theme (dark or light). Languages: Russian, English, Portuguese (Brazil).

`neri-calc shot -o DIR [--lang en] [--theme light]` renders the window to PNG without Wayland. `cargo test` runs the parser, converter, history and pad tests.
