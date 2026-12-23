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

## Math mode

Switch with the "normal | math" buttons or ctrl+m (remembered in `~/.local/state/neri/calc-settings.json`, mode 0600). The window asks for a wider size.

- Keys in four pages: trig (sin cos tan asin acos atan sinh cosh tanh, constants pi e tau phi c g), log (ln log log2 logb exp 10^x e^x x^y x^2 x^3 1/x cbrt nthroot n! sign), num (abs floor ceil round mod gcd lcm nCr nPr, memory M+ M- MR MC), bits (0x 0b 0o, A-F, and or xor not shl shr; the display shows HEX, BIN and OCT).
- DEG / RAD / GRAD button; format button (auto, fixed, sci, eng, a/b fractions); 1 to 15 digits.
- `ans` is the last result. Variables: type a name, press `=`, type a value, press Enter (`x=5`, then `x*2`). Functions: `f(x)=x^2+1`, then `f(3)`. Arguments are separated by `,` or `;`. Hex `0xFF`, binary `0b101`, octal `0o17`, `1.5e3`.
- Plain errors: "log needs a number above zero", "factorial needs a whole number >= 0", "cannot divide by zero".
