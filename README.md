# Paddle '76

<p align="center">
  <img src="assets/paddle76-banner.png" alt="Paddle '76 logo on a retro striped background" width="600">
</p>

Paddle '76 is an experimental game inspired by the late-1970s Grandstand
*Squash* consoles. It includes a Rust desktop game and a port for the ZX
Spectrum 48K. The project was developed by the repository owner, Neil Feltham,
with AI assistance from GitHub Copilot.

Paddle '76 is an independent, unofficial project. It is not affiliated with,
endorsed by, or sponsored by Atari, Sinclair, Amstrad, Sky, Grandstand, or
any other owner of third-party names or trademarks mentioned in this project.
ZX Spectrum and Sinclair are referenced descriptively for compatibility and
inspiration. Grandstand and Squash are referenced as historical console
inspiration.

## Desktop game

The setup screen offers one or two players, paddle size, ball angle and speed,
colour, scanlines, keyboard or joystick controls, and autoserve. Paddle movement
and off-centre hits add slice and spin. First to 11 points with a two-point
lead wins.
Ball movement uses short physics steps to keep rallies responsive during
occasional slow frames; choose slow or fast ball speed in setup.

- Player 1: W/S; player 2: up/down arrows.
- Space serves; P pauses or resumes; Escape returns to setup; Enter starts a
  new match after a win.
- Joysticks use the left stick or D-pad to move and the South button (A/X) to
  serve or replay. The Pause/Resume button pauses play.

If audio output is unavailable, the game remains playable and reports the
error in the UI and terminal.

Install Rust and Cargo. On Debian or Ubuntu, install the native build
dependencies first:

```bash
sudo apt install pkg-config libudev-dev libasound2-dev
```

Then run:

```bash
cargo run
cargo test
```

If a network drive causes incremental compilation cache errors, use
`CARGO_TARGET_DIR="$HOME/.cache/paddle76-target" cargo run` (or `cargo test`).
Linux packaging scripts expect the default `target` directory.

## ZX Spectrum 48K version

Load the [Spectrum TAP](ports/zx-spectrum/paddle76.tap) with `LOAD ""`. Its BASIC
loader displays a loading screen, loads the Z80 game at address 30000 and
starts it automatically. The menu plays an original beeper tune; wall and
paddle hits have different pitches. First to 11 with a two-point lead wins.

- Player 1: A/Z; player 2: O/L. Space starts, serves and returns to the menu.
- Menu: 1/2 players, 3/4 small/large paddles, 5/6 slow/fast, 7/8 white/green.
  Defaults are one player, small paddles, slow speed and white.
- 1/2 can also select player mode while waiting to serve.

To rebuild the TAP, install Pasmo and run:

```bash
python3 ports/zx-spectrum/build.py
```

The checked-in [menu screen](ports/zx-spectrum/menu.scr) is assembled into the
game, and the [loading screen](ports/zx-spectrum/loading.scr) is included in
the tape. To regenerate both screens and their
[menu](ports/zx-spectrum/menu-preview.png) and
[loading](ports/zx-spectrum/loading-preview.png) previews, install Pillow and
run `python3 ports/zx-spectrum/make_menu.py`.
For the Spectrum regression tests, install Pasmo and libz80ex, then run
`python3 -m unittest discover -s ports/zx-spectrum -p 'test_*.py'`.

## Packages

### Linux AppImage

The x86_64 AppImage is available at
[dist/Paddle-76-x86_64.AppImage](./dist/Paddle-76-x86_64.AppImage). To rebuild it,
install `appimagetool` and run:

```bash
APPIMAGETOOL=/path/to/appimagetool packaging/linux/build-appimage.sh
```

### Linux Snap

The amd64 Snap package is available at
[dist/paddle-76_0.1.0_amd64.snap](./dist/paddle-76_0.1.0_amd64.snap). To rebuild
it, run:

```bash
packaging/snap/build-snap.sh
```

Install the local package with:

```bash
sudo snap install --dangerous dist/paddle-76_0.1.0_amd64.snap
```

### Linux Flatpak

The x86_64 Flatpak bundle is available at
[dist/Paddle-76.flatpak](./dist/Paddle-76.flatpak). To rebuild it, install Cargo,
the Flatpak CLI, and the Freedesktop Platform 26.08 runtime, then run:

```bash
packaging/flatpak/build-flatpak.sh
```

Install the local bundle with:

```bash
flatpak install --user dist/Paddle-76.flatpak
```

### Windows

The x86_64 [WiX installer](./dist/Paddle-76-Setup.msi) includes a feature
selection screen where the optional desktop shortcut can be enabled. It
installs a Start Menu shortcut and can be removed through Windows settings.
The [portable ZIP](./dist/Paddle-76-Portable.zip) can be extracted and run
without installation.

To rebuild on Linux, install Rust, the `x86_64-pc-windows-gnu` Rust target,
MinGW-w64, `zip`, and WiX 6 with `WixToolset.UI.wixext`:

```bash
rustup target add x86_64-pc-windows-gnu
wix extension add -g WixToolset.UI.wixext/6.0.2
packaging/windows/build-windows.sh
```

For WiX under Wine, set `WIX_WINE_DOTNET`, `WIX_WINE_DLL` and
`WIX_UI_EXTENSION` to the corresponding Windows files before running the script.

## Credits

The Righteous font by Astigmatic is distributed under the
[SIL Open Font License](assets/Righteous-OFL.txt).

## Licensing

The Paddle '76 source code is licensed under the
[MIT License](LICENSE). The Righteous font remains separately licensed under
the SIL Open Font License. Generated
[third-party dependency notices](THIRD_PARTY_LICENSES.html) cover Rust crates
and their licence texts.

Asset authorship and licence status are recorded in
[ASSETS.md](ASSETS.md).

Regenerate the dependency notices after changing dependencies:

```bash
cargo about generate -c about.toml \
  resources/cargo-about.hbs \
  -o THIRD_PARTY_LICENSES.html
```
