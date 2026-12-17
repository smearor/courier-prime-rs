//! The Courier Prime typeface, embedded.
//!
//! All 4 variants ship as [`EmbeddedFont`] entries, feature-gated
//! per variant so a binary only carries the weights it declares -
//! plus `all` for the whole set [`COURIER_PRIME`]. The font is
//! OFL-licensed (`assets/FONT-LICENSE.txt`), upstream at
//! <https://github.com/quoteunquoteapps/CourierPrime>.

pub use smearor_commons_font::EmbeddedFont;
pub use smearor_commons_font::EmbeddedFonts;

/// `CourierPrime-Bold.ttf` - bold.
#[cfg(feature = "bold")]
pub const COURIER_PRIME_BOLD: EmbeddedFont = EmbeddedFont {
    name: "CourierPrime-Bold.ttf",
    bytes: include_bytes!("../assets/CourierPrime-Bold.ttf"),
};

/// `CourierPrime-BoldItalic.ttf` - bold italic.
#[cfg(feature = "bold-italic")]
pub const COURIER_PRIME_BOLD_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "CourierPrime-BoldItalic.ttf",
    bytes: include_bytes!("../assets/CourierPrime-BoldItalic.ttf"),
};

/// `CourierPrime-Italic.ttf` - italic.
#[cfg(feature = "italic")]
pub const COURIER_PRIME_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "CourierPrime-Italic.ttf",
    bytes: include_bytes!("../assets/CourierPrime-Italic.ttf"),
};

/// `CourierPrime-Regular.ttf` - regular.
#[cfg(feature = "regular")]
pub const COURIER_PRIME_REGULAR: EmbeddedFont = EmbeddedFont {
    name: "CourierPrime-Regular.ttf",
    bytes: include_bytes!("../assets/CourierPrime-Regular.ttf"),
};

/// All bundled Courier Prime variants.
#[cfg(feature = "all")]
pub const COURIER_PRIME: EmbeddedFonts = EmbeddedFonts::new(&[COURIER_PRIME_BOLD, COURIER_PRIME_BOLD_ITALIC, COURIER_PRIME_ITALIC, COURIER_PRIME_REGULAR]);
