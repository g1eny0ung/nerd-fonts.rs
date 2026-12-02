# nerd-fonts.rs

[![CI](https://github.com/g1eny0ung/nerd-fonts.rs/actions/workflows/ci.yml/badge.svg)](https://github.com/g1eny0ung/nerd-fonts.rs/actions/workflows/ci.yml)
![Crates.io](https://img.shields.io/crates/v/nerd_fonts)

[Nerd Fonts](https://github.com/ryanoasis/nerd-fonts) (`v3.5.1`) in rust.

## Preinstall

[https://github.com/ryanoasis/nerd-fonts#font-installation](https://github.com/ryanoasis/nerd-fonts#font-installation)

## How to use

In your `Cargo.toml`, add:

```toml
[dependencies]
nerd_fonts = "0.2"
```

> **Note**: `0.2` upgrades to Nerd Fonts v3 (`v3.5.1`) and `yaml-rust2`. Some icon names changed in Nerd Fonts v3 (for example, Material Design Icons were renamed from `mdi-*` to `md-*`).

Use `NerdFonts::load` to load:

```rust
use nerd_fonts::NerdFonts;

let nf = NerdFonts {
    nf: NerdFonts::load(),
};

let nf_custom_c = nf.get("custom-c").unwrap(); // '\u{e61e}'
```

## How to develop

```sh
git clone https://github.com/g1eny0ung/nerd-fonts.rs.git && cd nerd-fonts.rs

cd bin/nerd_fonts_css_to_yaml && ./generate-nerd-fonts-yaml.sh

cd ../..

cargo test
```

## How to contribute

Pull a request or open an issue to describe your changes or problems.

## License

MIT @ g1eny0ung
