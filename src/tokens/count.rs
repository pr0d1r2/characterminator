//! What a figure counts, and how it was arrived at (V10).
//!
//! Two tiers, both `itok`'s: the cheap proxy over a file's bytes, and
//! o200k through a real tokenizer. The method rides along with every
//! number, so nothing downstream has to remember which tier ran.
//!
//! The real tier exists only in a build with the `bpe` feature (V143). A
//! build without it has no tokenizer to ask, so a request for one gets the
//! estimate LABELLED as the estimate: the caller refuses `--bpe` before it
//! gets here, and if one ever slips through, the figure still says what it
//! is rather than wearing a label it did not earn (V10).
//!
//! Only TEXT is counted: the caller reads the file, and an unreadable one
//! is its error, never a zero. Zero is what an empty file costs; spending
//! it on "could not read" would quietly understate every total.

use crate::tokens::{Count, Method};

/// Count text already in memory -- the "after" side of a rewrite, which
/// exists nowhere on disk to be read back.
#[must_use]
pub(crate) fn of_text(text: &str, method: Method) -> Count {
    match method {
        Method::Estimate => estimated(text),
        Method::Bpe => measured(text),
    }
}

/// The cheap proxy, bytes/4.
fn estimated(text: &str) -> Count {
    let tokens = itok::estimate::dummy(width(text));
    Count {
        tokens,
        method: Method::Estimate,
    }
}

/// o200k through `itok`'s real tokenizer.
#[cfg(feature = "bpe")]
fn measured(text: &str) -> Count {
    Count {
        tokens: itok::bpe::count(text),
        method: Method::Bpe,
    }
}

/// No tokenizer in this build (V143): the estimate, labelled as one.
#[cfg(not(feature = "bpe"))]
fn measured(text: &str) -> Count {
    estimated(text)
}

/// A text's byte length, saturating. The cheap tier takes a `u64`, and a
/// cast that wrapped would report a smaller file than the one in hand.
fn width(text: &str) -> u64 {
    u64::try_from(text.len()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A count carries the method it was asked for. Without this the two
    /// tiers become one number wearing either label.
    #[test]
    fn a_count_carries_its_method() {
        let cheap = of_text("hi", Method::Estimate);
        assert_eq!(cheap.method, Method::Estimate);
    }

    #[cfg(feature = "bpe")]
    #[test]
    fn a_real_count_is_labelled_bpe() {
        assert_eq!(of_text("hi", Method::Bpe).method, Method::Bpe);
    }

    /// V143 with V10: a build with no tokenizer never labels a figure as
    /// the tokenizer's. What it returns is the estimate, and says so.
    #[cfg(not(feature = "bpe"))]
    #[test]
    fn without_the_tokenizer_a_count_is_never_labelled_bpe() {
        let got = of_text("hello there", Method::Bpe);
        assert_eq!(got, of_text("hello there", Method::Estimate));
    }
}
