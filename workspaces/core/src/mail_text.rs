//! What a person wrote in a message, apart from what it quotes and what machines send.

/// The Gmail categories of mail that nobody waits for: newsletters, notifications and the like.
pub(crate) const AUTOMATIC_LABELS: &str =
    "'CATEGORY_PROMOTIONS', 'CATEGORY_SOCIAL', 'CATEGORY_UPDATES', 'CATEGORY_FORUMS'";

/// The lines of the writer, trimmed: without the mail they reply to and without their signature.
pub(crate) fn own_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim)
        .take_while(|line| !starts_quoted_mail(line) && *line != "--")
        .filter(|line| !line.starts_with('>'))
}

/// Whether the writer of a message asks something.
pub(crate) fn asks(text: &str) -> bool {
    own_lines(text).any(has_question_mark)
}

/// Addresses that nobody reads.
pub(crate) fn is_machine(address: &str) -> bool {
    let name = address.split('@').next().unwrap_or_default();
    let name = name.replace(['-', '_', '.'], "");
    ["noreply", "donotreply", "mailerdaemon"]
        .iter()
        .any(|machine| name.contains(machine))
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
    use super::*;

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

    #[test]
    fn keeps_the_lines_of_the_writer() {
        let text = "Ciao Bob,\n> quoted\n  see you  \n-- \nAda\nPhone 123";
        assert_eq!(
            own_lines(text).collect::<Vec<_>>(),
            ["Ciao Bob,", "see you"]
        );
    }

    #[test]
    fn knows_the_addresses_of_machines() {
        for address in [
            "no-reply@example.com",
            "do_not_reply@x.example",
            "MAILER-DAEMON@x",
        ] {
            assert!(is_machine(&address.to_lowercase()), "{address}");
        }
        assert!(!is_machine("noreen@example.com"));
    }
}
