# xkb-switch-niri

This library provides [xkb-switch](https://github.com/sergei-mironov/xkb-switch)-compatible
API on [Niri](https://github.com/niri-wm/niri). Mainly useful as a backend
for [vim-xkbswitch](https://github.com/lyokha/vim-xkbswitch) plugin.

## Installation

```bash
cargo build --release
sudo install target/release/libxkbswitchniri.so /usr/lib64/
```

## Usage with vim-xkbswitch

Follow instructions in [vim-xkbswitch](https://github.com/lyokha/vim-xkbswitch).
Minimal configuration is `let g:XkbSwitchEnabled = 1`.

Please note that this library uses layout names that are provided by Niri IPC,
which might be different from what you expect, e.g. `English (US)` instead of
`us`, `Russian` instead of `ru`. Use `niri msg keyboard-layouts` to see the
names.

## Credits

Inspired by [sway-vim-kbswitch](https://github.com/khaser/sway-vim-kbswitch)
