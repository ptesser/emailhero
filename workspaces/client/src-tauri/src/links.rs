use tauri::{AppHandle, Url};
use tauri_plugin_opener::OpenerExt;

/// Opens a link in the browser or in the mail app.
pub fn open(app: &AppHandle, url: &Url) {
    if is_safe(url)
        && let Err(error) = app.opener().open_url(url.as_str(), None::<&str>)
    {
        eprintln!("a link could not be opened: {error}");
    }
}

/// Anyone can write a link in an email: files and the schemes of other apps never reach the system.
fn is_safe(url: &Url) -> bool {
    ["http", "https", "mailto"].contains(&url.scheme())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_only_web_and_mail_addresses() {
        for (url, safe) in [
            ("https://example.com/a?b=c", true),
            ("mailto:ada@example.com", true),
            ("file:///etc/passwd", false),
            ("javascript:alert(1)", false),
            ("ssh://host", false),
        ] {
            assert_eq!(is_safe(&Url::parse(url).unwrap()), safe, "{url}");
        }
    }
}
