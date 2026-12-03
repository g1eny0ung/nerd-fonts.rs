# nerd-fonts.rs

[![CI](https://github.com/g1eny0ung/nerd-fonts.rs/actions/workflows/ci.yml/badge.svg)](https://github.com/g1eny0ung/nerd-fonts.rs/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/nerd_fonts.svg)](https://crates.io/crates/nerd_fonts)
[![Docs.rs](https://docs.rs/nerd_fonts/badge.svg)](https://docs.rs/nerd_fonts)
[![License: MIT](https://img.shields.io/crates/l/nerd_fonts.svg)](LICENSE)

Look up [Nerd Fonts](https://www.nerdfonts.com/) (`v3.5.1`) icons by name in Rust.

All glyph mappings are embedded at compile time, so no external files or network access are required at runtime.

## Prerequisites

To render the returned Unicode characters properly in your terminal or editor, install a patched Nerd Font first. See the [Nerd Fonts installation guide](https://github.com/ryanoasis/nerd-fonts#font-installation).

## Installation

Add `nerd_fonts` to your project using Cargo:

```sh
cargo add nerd_fonts
```

Or add it to your `Cargo.toml`:

```toml
[dependencies]
nerd_fonts = "0.2"
```

> **Note**: Requires Rust `1.85.0` or later (Edition 2024).

## Usage

Load the embedded icon table (Nerd Fonts `v3.5.1`) with `NerdFonts::load()` and look up glyphs with `get()`:

```rust
use nerd_fonts::NerdFonts;

fn main() {
    let nf = NerdFonts {
        nf: NerdFonts::load(),
    };

    let c_icon = nf.get("custom-c").unwrap();            // '\u{e61e}'
    let rust_icon = nf.get("md-language_rust").unwrap(); // '\u{f1617}'
    let heart_icon = nf.get("oct-heart").unwrap();       // '\u{2665}'

    println!("{c_icon} {rust_icon} {heart_icon}");

    assert_eq!(nf.get("nonexistent"), None);
}
```

### Finding Icon Names

Browse available icons on the [Nerd Fonts Cheat Sheet](https://www.nerdfonts.com/cheat-sheet) and strip the leading `nf-` prefix from the class name:

| Cheat Sheet Class Name | Key in `nerd_fonts` |
| ---------------------- | ------------------- |
| `nf-custom-c`          | `"custom-c"`        |
| `nf-md-language_rust`  | `"md-language_rust"`|
| `nf-cod-account`       | `"cod-account"`     |
| `nf-oct-heart`         | `"oct-heart"`       |

> **Note**: The embedded glyph table and examples above correspond to Nerd Fonts `v3.5.1`. The official Cheat Sheet still displays some deprecated/removed legacy names from earlier releases, which will return `None` here (for example, `mdi-altimeter` was removed and replaced by `md-altimeter`).

### Upgrading from `0.1` to `0.2`

- Upgraded glyph mappings to **Nerd Fonts v3** (`v3.5.1`). This includes breaking changes to icon names and code points:
  - 2,216 legacy icon names were removed (for example, Material Design Icons were renamed from `mdi-*` to `md-*`, and `dev-appstore` now returns `None`).
  - 18 retained icon names changed code points (for example, `fa-youtube` changed from `U+F167` to `U+F16A`).
- Migrated from `yaml-rust` to `yaml-rust2`. The return type of `NerdFonts::load()` and the public `NerdFonts::nf` field changed from `yaml_rust::Yaml` to `yaml_rust2::Yaml`, so callers referencing the type explicitly need to migrate.
- Embedded the generated YAML resource at compile time.

## Development

```sh
git clone https://github.com/g1eny0ung/nerd-fonts.rs.git
cd nerd-fonts.rs

# Run tests
cargo test
```

To update the embedded glyph mappings to a newer Nerd Fonts release (defaults to `v3.5.1`):

```sh
cd bin/nerd_fonts_css_to_yaml
./generate-nerd-fonts-yaml.sh [VERSION]
cd ../..
cargo test
```

## Contributing

Contributions are welcome! Feel free to open an issue or submit a pull request.

## License

Licensed under the [MIT License](LICENSE) © [g1eny0ung](https://github.com/g1eny0ung).

Glyph mapping data is derived from [Nerd Fonts](https://github.com/ryanoasis/nerd-fonts) (Copyright (c) 2014 Ryan L McIntyre, MIT License). See [NOTICE](NOTICE) for full upstream copyright and license details.
