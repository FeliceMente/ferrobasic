//! `SimpleDateFormat` patterns: what `applyPattern` accepts, and the
//! fields and literal text a pattern is made of.

/// The pattern letters `SimpleDateFormat` knows.
pub const LETTERS: &[u8] = b"GyMdkHmsSEDFwWahKzZYuXL";

/// A piece of a compiled pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// A run of one pattern letter.
    Field { letter: u8, count: usize },
    /// Text matched and written as it is.
    Literal(Vec<u16>),
}

/// A pattern `applyPattern` accepted, with its text as `toPattern`
/// gives it back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    pub text: Vec<u16>,
    pub items: Vec<Item>,
}

/// Compiles a pattern, or gives the message of the
/// `IllegalArgumentException` `applyPattern` raises.
pub fn compile(text: &[u16]) -> Result<Pattern, String> {
    let mut items: Vec<Item> = Vec::new();
    let mut literal: Vec<u16> = Vec::new();
    let mut quoted = false;
    let mut i = 0;
    let quote = u16::from(b'\'');
    while i < text.len() {
        let c = text[i];
        if c == quote {
            if text.get(i + 1) == Some(&quote) {
                literal.push(quote);
                i += 2;
                continue;
            }
            quoted = !quoted;
            i += 1;
            continue;
        }
        let letter = u8::try_from(c).ok().filter(u8::is_ascii_alphabetic);
        match letter {
            Some(letter) if !quoted => {
                if !LETTERS.contains(&letter) {
                    return Err(format!("Illegal pattern character '{}'", letter as char));
                }
                let mut count = 1;
                while text.get(i + count) == Some(&c) {
                    count += 1;
                }
                // Java checks the letter after a run before the run.
                if let Some(next) = text.get(i + count).and_then(|&c| u8::try_from(c).ok())
                    && next.is_ascii_alphabetic()
                    && !LETTERS.contains(&next)
                {
                    return Err(format!("Illegal pattern character '{}'", next as char));
                }
                if letter == b'X' && count > 3 {
                    return Err(format!("invalid ISO 8601 format: length={count}"));
                }
                if !literal.is_empty() {
                    items.push(Item::Literal(std::mem::take(&mut literal)));
                }
                items.push(Item::Field { letter, count });
                i += count;
            }
            _ => {
                literal.push(c);
                i += 1;
            }
        }
    }
    if quoted {
        return Err("Unterminated quote".into());
    }
    if !literal.is_empty() {
        items.push(Item::Literal(literal));
    }
    Ok(Pattern {
        text: text.to_vec(),
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf16(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn errors() {
        assert_eq!(
            compile(&utf16("invalid")).unwrap_err(),
            "Illegal pattern character 'i'"
        );
        assert_eq!(compile(&utf16("'abc")).unwrap_err(), "Unterminated quote");
        assert_eq!(
            compile(&utf16("ab'")).unwrap_err(),
            "Illegal pattern character 'b'"
        );
        assert_eq!(
            compile(&utf16("XXXX")).unwrap_err(),
            "invalid ISO 8601 format: length=4"
        );
        let p = compile(&utf16("yyyy''")).unwrap();
        assert_eq!(
            p.items,
            vec![
                Item::Field {
                    letter: b'y',
                    count: 4
                },
                Item::Literal(utf16("'"))
            ]
        );
    }
}
