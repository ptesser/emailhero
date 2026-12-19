/// Whether the writer of a message asks something, leaving out the mail they reply to.
pub fn asks(text: &str) -> bool {
    text.lines()
        .map(str::trim)
        .take_while(|line| !starts_quoted_mail(line) && *line != "--")
        .filter(|line| !line.starts_with('>'))
        .any(has_question_mark)
}

/// The line that mail programs write above the message they quote, in English and in Italian.
fn starts_quoted_mail(line: &str) -> bool {
    let line = line.to_lowercase();
    line.ends_with("wrote:")
        || line.ends_with("ha scritto:")
        || line == "scritto:"
        || ["from:", "da:"].iter().any(|start| line.starts_with(start))
        || (line.starts_with("---") && (line.contains("original") || line.contains("forwarded")))
}

/// Not the one inside an address such as `https://example.com/?page=2`.
fn has_question_mark(line: &str) -> bool {
    line.split_whitespace().any(|word| {
        let word = word.trim_end_matches(|c: char| !c.is_alphanumeric() && c != '?');
        word.ends_with('?') && !word.contains("://")
    })
}

#[cfg(test)]
mod tests {
    use super::asks;

    #[test]
    fn finds_a_question_of_the_writer() {
        for text in [
            "Ciao,\ncome va?",
            "Can you (really?) come",
            "Davvero?! Grazie",
            "\"Quando?\" mi chiedo",
        ] {
            assert!(asks(text), "{text}");
        }
    }

    #[test]
    fn leaves_out_addresses_and_quoted_mail() {
        for text in [
            "Guarda https://example.com/?page=2 e https://example.com/?",
            "Grazie mille\n\nIl giorno ven 13 nov 2026 Bob <bob@example.com> ha scritto:\nCome va?",
            "Grazie\nIl giorno ven 13 nov 2026 Bob <bob@example.com> ha\nscritto:\n> Come va?",
            "Thanks\nOn Fri, Nov 13, 2026 Bob wrote:\nHow are you?",
            "Ok\n-----Original Message-----\nHow are you?",
            "Ok\nDa: Bob\nInviato: venerdì\nCome va?",
            "Ok\n> Come va?",
            "Ok\n--\nServe aiuto?",
        ] {
            assert!(!asks(text), "{text}");
        }
    }
}
