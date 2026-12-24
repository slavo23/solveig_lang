//! Bounded arbitrary-byte and depth-boundary source generation.
//! The parser itself accepts UTF-8 text, so arbitrary bytes cross through an
//! explicit lossy decoding boundary before lossless CST reconstruction.

use solveig_base::Session;
use solveig_syntax::lowering::parse_source;
use solveig_syntax::parser::MAX_SYNTAX_NESTING;

const MAX_SOURCE_BYTES: usize = 8 * 1024;

/// Exercises parsing and lossless CST reconstruction for one arbitrary input.
pub fn exercise(input: &[u8]) {
    let (source, expect_lossless) = source_from_bytes(input);
    let session = Session::new();
    let file = session.add_file("<fuzz>", source.clone());
    let parsed = parse_source(&session, file, &source);

    if expect_lossless {
        assert_eq!(parsed.cst.reconstruct_text(&source), source);
    }
}

fn source_from_bytes(input: &[u8]) -> (String, bool) {
    let Some((&mode, payload)) = input.split_first() else {
        return (String::new(), true);
    };
    let payload = &payload[..payload.len().min(MAX_SOURCE_BYTES)];

    match mode % 4 {
        0 => (String::from_utf8_lossy(payload).into_owned(), false),
        1 => (
            String::from_utf8(payload.to_vec())
                .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned()),
            false,
        ),
        2 => nested_source(payload, '(', ')'),
        _ => nested_source(payload, '[', ']'),
    }
}

fn nested_source(payload: &[u8], open: char, close: char) -> (String, bool) {
    let offset = payload.first().copied().unwrap_or(1) % 3;
    let depth = MAX_SYNTAX_NESTING.saturating_sub(1) + usize::from(offset);
    let body = payload
        .get(1..)
        .unwrap_or_default()
        .iter()
        .take(32)
        .map(|byte| char::from(b'a' + byte % 26))
        .collect::<String>();
    let body = if body.is_empty() { "x" } else { &body };

    (
        format!(
            "main = {}{}{}\n",
            open.to_string().repeat(depth),
            body,
            close.to_string().repeat(depth)
        ),
        depth <= MAX_SYNTAX_NESTING,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_corpus_covers_bytes_unicode_and_depth_boundaries() {
        let corpus: &[&[u8]] = &[
            include_bytes!("../corpus/parser_lossless/raw-layout.seed"),
            include_bytes!("../corpus/parser_lossless/unicode.seed"),
            include_bytes!("../corpus/parser_lossless/paren-boundary.seed"),
            include_bytes!("../corpus/parser_lossless/list-boundary.seed"),
            b"\x00\xff\xfe\x00import (\n",
            "\x01main = \"Здравствуйте, 世界\"\n".as_bytes(),
            b"\x02\x00x",
            b"\x02\x01x",
            b"\x02\x02x",
            b"\x03\x02x",
        ];

        for input in corpus {
            exercise(input);
        }
    }
}
