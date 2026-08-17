//! quick-xml >= 0.38 reports entity/character references (`&amp;`, `&#x27;`)
//! as `Event::GeneralRef` instead of unescaping them inside `Event::Text`.
//! Every text-collecting reader in this crate resolves them through here so
//! ampersands and friends survive the upgrade.

use quick_xml::events::BytesRef;

/// Text for a `GeneralRef` event: numeric char refs and the five predefined
/// XML entities. Unknown entities resolve to `None` and are dropped, which
/// matches the old `unescape()` behaviour of skipping unresolvable text.
pub(crate) fn resolve_general_ref(r: &BytesRef<'_>) -> Option<String> {
    if let Ok(Some(ch)) = r.resolve_char_ref() {
        return Some(ch.to_string());
    }
    let name = r.decode().ok()?;
    quick_xml::escape::resolve_predefined_entity(&name).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_predefined_and_char_refs() {
        assert_eq!(
            resolve_general_ref(&BytesRef::new("amp")).as_deref(),
            Some("&")
        );
        assert_eq!(
            resolve_general_ref(&BytesRef::new("lt")).as_deref(),
            Some("<")
        );
        assert_eq!(
            resolve_general_ref(&BytesRef::new("#x27")).as_deref(),
            Some("'")
        );
        assert_eq!(
            resolve_general_ref(&BytesRef::new("#65")).as_deref(),
            Some("A")
        );
        assert_eq!(resolve_general_ref(&BytesRef::new("nbsp")), None);
    }

    #[test]
    fn reader_text_with_refs_roundtrips() {
        let mut reader = quick_xml::Reader::from_str("<a>x &amp; y &#x27;z&#x27; &lt;w&gt;</a>");
        let mut out = String::new();
        loop {
            match reader.read_event().unwrap() {
                quick_xml::events::Event::Text(t) => out.push_str(&t.decode().unwrap()),
                quick_xml::events::Event::GeneralRef(r) => {
                    eprintln!("ref content={:?}", r.decode());
                    if let Some(s) = resolve_general_ref(&r) {
                        out.push_str(&s)
                    }
                }
                quick_xml::events::Event::Eof => break,
                _ => {}
            }
        }
        assert_eq!(out, "x & y 'z' <w>");
    }
}
