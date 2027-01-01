//! Word wrapping for short text blocks, without allocating: lines are
//! slices of the original string. Widths count characters, not bytes, so
//! accented text wraps and centres like any other.

use heapless::Vec;

use crate::render::Renderer;

/// The line [`first_line`] took off a text.
pub struct Line<'a> {
    pub text: &'a str,
    /// What's left for the lines after it.
    pub rest: &'a str,
    /// The line ends inside a word.
    pub broken: bool,
}

/// Take the first line off `text`: as many words as fit in `max` characters.
/// A word too long for a whole line is broken, `short` characters early to
/// leave room for a hyphen.
pub fn first_line(text: &str, max: usize, short: usize) -> Line<'_> {
    let text = text.trim_start_matches(' ');
    // Where the last word that fits ends.
    let mut end = None;
    let mut in_word = false;
    for (n, (i, c)) in text.char_indices().chain([(text.len(), ' ')]).enumerate() {
        if n > max {
            break;
        }
        if c == ' ' && in_word {
            // French puts a space before these. Keep them with their word.
            let mark = cfg!(feature = "lang-fr")
                && matches!(text[i..].chars().nth(1), Some('?' | '!' | ':' | ';'));
            if !mark || end.is_none() {
                end = Some(i);
            }
        }
        in_word = c != ' ';
    }
    let broken = end.is_none() && !text.is_empty();
    let cut = end.unwrap_or_else(|| {
        let keep = max.saturating_sub(short).max(1);
        text.char_indices().nth(keep).map_or(text.len(), |(i, _)| i)
    });
    Line { text: &text[..cut], rest: text[cut..].trim_start_matches(' '), broken }
}

/// Break `text` at spaces into lines of at most `max` characters, starting a
/// new line at each newline. A word longer than that carries on over the
/// next line.
pub fn lines(text: &str, max: usize) -> impl Iterator<Item = &str> {
    text.split('\n').flat_map(move |paragraph| {
        let mut rest = Some(paragraph);
        core::iter::from_fn(move || {
            let line = first_line(rest?, max, 0);
            rest = (!line.rest.is_empty()).then_some(line.rest);
            Some(line.text)
        })
    })
}

/// The first `N` of the [`lines`] of `text`.
pub fn wrap<const N: usize>(text: &str, max: usize) -> Vec<&str, N> {
    lines(text, max).take(N).collect()
}

/// Draw wrapped lines centred on `cx` in the small font, starting at `y`.
pub fn draw_centered_small(r: &mut Renderer, lines: &[&str], cx: i32, y: i32, line_h: i32) {
    for (i, line) in lines.iter().enumerate() {
        r.draw_text_small_centered(line, cx, y + i as i32 * line_h);
    }
}

/// Draw wrapped lines centred on `cx` in the regular 6x10 font.
pub fn draw_centered(r: &mut Renderer, lines: &[&str], cx: i32, y: i32, line_h: i32) {
    for (i, line) in lines.iter().enumerate() {
        r.draw_text_centered(line, cx, y + i as i32 * line_h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breaks_at_spaces_and_newlines() {
        assert_eq!(wrap::<8>("the cat sat on the mat", 10)[..], ["the cat", "sat on the", "mat"]);
        assert_eq!(wrap::<8>("one\n\ntwo", 10)[..], ["one", "", "two"]);
    }

    #[test]
    fn counts_characters_and_never_loses_part_of_a_word() {
        assert_eq!(wrap::<8>("été déjà", 8)[..], ["été déjà"]);
        assert_eq!(wrap::<8>("a ééééééé b", 5)[..], ["a", "ééééé", "éé b"]);
    }
}
