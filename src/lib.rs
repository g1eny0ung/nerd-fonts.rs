//! [Nerd Fonts](https://github.com/ryanoasis/nerd-fonts) in rust.
//!
//! # How to use

//! In your `Cargo.toml`, add:

//! ```toml
//! [dependencies]
//! nerd_fonts = "0.1"
//! ```

//! Then import it:

//! ```rust
//! extern crate nerd_fonts;
//! ```

//! Use `NerdFonts::load` to load:

//! ```rust
//! use nerd_fonts::NerdFonts;

//! let nf = NerdFonts {
//!     nf: NerdFonts::load(),
//! };

//! let nf_custom_c = nf.get("custom-c").unwrap(); // '\u{e61e}'
//! ```

use std::char;

use yaml_rust2::{Yaml, YamlLoader};

const NERD_FONTS_YAML: &str = include_str!("../resources/nerd-fonts-generated.yaml");

/// NerdFonts includes nf field which stores the whole nerd fonts Yaml.
pub struct NerdFonts {
    pub nf: Yaml,
}

impl NerdFonts {
    /// Load nerd fonts.
    pub fn load() -> Yaml {
        YamlLoader::load_from_str(NERD_FONTS_YAML)
            .unwrap()
            .pop()
            .unwrap()
    }

    /// Get the single font by name.
    pub fn get(&self, name: &str) -> Option<char> {
        if let Some(f) = self.nf[name].as_str() {
            u32::from_str_radix(f, 16).ok().and_then(char::from_u32)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::NerdFonts;

    #[test]
    fn nerd_fonts_works() {
        let nf = NerdFonts {
            nf: NerdFonts::load(),
        };

        assert_eq!(nf.get("custom-c").unwrap(), '\u{e61e}');
        assert_eq!(nf.get("weather-windy").unwrap(), '\u{e31e}');
        assert_eq!(nf.get("fae-cheese").unwrap(), '\u{e264}');
        assert_eq!(nf.get("cod-account").unwrap(), '\u{eb99}');
        assert_eq!(nf.get("md-language_rust").unwrap(), '\u{f1617}');
        assert_eq!(nf.get("oct-heart").unwrap(), '\u{2665}');
        assert_eq!(nf.get("abc"), None);
    }
}
