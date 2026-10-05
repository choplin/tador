/// Converts externally editable text into Urushi-safe plain text.
///
/// Urushi deliberately rejects terminal control characters. llm-wiki keeps
/// that invariant at its presentation boundary while making rejected bytes
/// visible instead of panicking on externally edited Markdown or filenames.
pub(crate) fn safe(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for character in input.chars() {
        match character {
            '\n' | '\t' => output.push(character),
            _ if character.is_control() => output.extend(character.escape_default()),
            _ => output.push(character),
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_terminal_controls_but_keeps_markdown_lines() {
        assert_eq!(safe("a\n\tb\x1b\r"), "a\n\tb\\u{1b}\\r");
    }
}
