# desider-hello-world

Minimal Desider window / popup demo built with libdesider.

## Usage

```bash
cargo run -- [--type=1|2|3] [options]
```

- `--type=1`: reserved placeholder
- `--type=2` (default): frosted window card with a floating topbar and window controls
- `--type=3`: standalone popup card (no topbar)

Options:

- `--title="text"`: window title (type 2 topbar title)
- `--text="text"`: main message
- `--button="text"`: replace the default two buttons with one custom button
- `--button=no`: show no buttons
- `--disable-maximize`: hide the maximize control and make the window non-resizable
- `--disable-minimize`: hide the minimize control

## Build

Requires Rust, GTK 4 and `libdesider` checked out next to this repository
(`../libdesider`):

```bash
cargo build --release
```

To build the Arch package from this repository (requires `libdesider` checked
out at `../libdesider`):

```bash
cd packaging/arch && makepkg -f
```

## License

desider-hello-world is licensed under GPL-3.0-or-later. See [LICENSE](LICENSE).
