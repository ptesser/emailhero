use std::{
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

use url::Url;

use super::AuthError;

const POLL: Duration = Duration::from_millis(50);
// Browsers open connections ahead of need, and leave them silent.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(1);
const MAX_REQUEST: usize = 16 * 1024;

/// Receives the one redirect that ends a sign-in in the browser. It reads a single GET line, for
/// which an HTTP server crate would bring more code than it saves.
pub struct Loopback {
    listener: TcpListener,
    origin: String,
}

impl Loopback {
    pub fn bind() -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        let origin = format!("http://127.0.0.1:{}", listener.local_addr()?.port());
        Ok(Self { listener, origin })
    }

    pub fn redirect_uri(&self) -> &str {
        &self.origin
    }

    /// Returns the authorization code. Requests without the expected state are not answers to this
    /// sign-in: they are refused and the wait goes on.
    pub fn wait_for_code(
        &self,
        state: &str,
        landing_text: &str,
        timeout: Duration,
        cancelled: &AtomicBool,
    ) -> Result<String, AuthError> {
        let deadline = Instant::now() + timeout;
        loop {
            if cancelled.load(Ordering::Relaxed) {
                return Err(AuthError::Cancelled);
            }
            if Instant::now() >= deadline {
                return Err(AuthError::TimedOut);
            }
            match self.listener.accept() {
                Ok((stream, _)) => {
                    if let Ok(Some(answer)) = self.answer(stream, state, landing_text) {
                        return answer;
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => thread::sleep(POLL),
                Err(error) => return Err(error.into()),
            }
        }
    }

    fn answer(
        &self,
        mut stream: TcpStream,
        state: &str,
        landing_text: &str,
    ) -> io::Result<Option<Result<String, AuthError>>> {
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(REQUEST_TIMEOUT))?;
        stream.set_write_timeout(Some(REQUEST_TIMEOUT))?;
        let answer = read_target(&mut stream)?
            .and_then(|target| Url::parse(&format!("{}{target}", self.origin)).ok())
            .and_then(|url| parse_answer(&url, state));
        let (status, text) = match answer {
            Some(_) => ("200 OK", landing_text),
            None => ("404 Not Found", ""),
        };
        // the browser tab is a courtesy: the sign-in goes on even if it is already closed
        let _ = stream.write_all(page(status, text).as_bytes());
        Ok(answer)
    }
}

fn read_target(stream: &mut TcpStream) -> io::Result<Option<String>> {
    let mut request = Vec::new();
    let mut chunk = [0; 1024];
    while !request.windows(4).any(|end| end == b"\r\n\r\n") && request.len() < MAX_REQUEST {
        match stream.read(&mut chunk)? {
            0 => break,
            read => request.extend_from_slice(&chunk[..read]),
        }
    }
    let request = String::from_utf8_lossy(&request);
    let mut words = request.split_whitespace();
    Ok((words.next() == Some("GET"))
        .then(|| words.next().map(str::to_string))
        .flatten())
}

fn parse_answer(url: &Url, state: &str) -> Option<Result<String, AuthError>> {
    let value = |name: &str| {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    };
    if value("state")? != state {
        return None;
    }
    match (value("code"), value("error")) {
        (Some(code), _) => Some(Ok(code)),
        (None, Some(error)) if error == "access_denied" => Some(Err(AuthError::Denied)),
        (None, Some(error)) => Some(Err(AuthError::Rejected(error))),
        (None, None) => None,
    }
}

fn page(status: &str, text: &str) -> String {
    let text = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let body = format!(
        "<!doctype html><meta charset=\"utf-8\"><title>Email Enhancer</title>\
         <body style=\"font-family:system-ui;margin:4rem\"><p>{text}</p>"
    );
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::JoinHandle;

    fn get(origin: &str, target: &str) -> String {
        let mut stream = TcpStream::connect(origin.trim_start_matches("http://")).unwrap();
        write!(stream, "GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    }

    fn wait(timeout: Duration) -> (String, JoinHandle<Result<String, AuthError>>) {
        let loopback = Loopback::bind().unwrap();
        let origin = loopback.redirect_uri().to_string();
        let waiting = thread::spawn(move || {
            loopback.wait_for_code("s1", "Done <now>", timeout, &AtomicBool::new(false))
        });
        (origin, waiting)
    }

    #[test]
    fn returns_the_code_and_tells_the_user() {
        let (origin, waiting) = wait(Duration::from_secs(5));
        let response = get(&origin, "/?state=s1&code=4%2Fabc");
        assert!(response.contains("Done &lt;now&gt;"), "{response}");
        assert_eq!(waiting.join().unwrap().unwrap(), "4/abc");
    }

    #[test]
    fn ignores_requests_that_are_not_the_answer() {
        let (origin, waiting) = wait(Duration::from_secs(5));
        let _silent = TcpStream::connect(origin.trim_start_matches("http://")).unwrap();
        assert!(get(&origin, "/favicon.ico").starts_with("HTTP/1.1 404"));
        assert!(get(&origin, "/?state=other&code=stolen").starts_with("HTTP/1.1 404"));
        get(&origin, "/?state=s1&code=good");
        assert_eq!(waiting.join().unwrap().unwrap(), "good");
    }

    #[test]
    fn reports_a_refused_consent() {
        let (origin, waiting) = wait(Duration::from_secs(5));
        get(&origin, "/?state=s1&error=access_denied");
        assert!(matches!(waiting.join().unwrap(), Err(AuthError::Denied)));
    }

    #[test]
    fn stops_when_the_time_is_over_or_the_user_cancels() {
        let (_, waiting) = wait(Duration::ZERO);
        assert!(matches!(waiting.join().unwrap(), Err(AuthError::TimedOut)));

        let cancelled = Loopback::bind().unwrap().wait_for_code(
            "s1",
            "",
            Duration::from_secs(5),
            &AtomicBool::new(true),
        );
        assert!(matches!(cancelled, Err(AuthError::Cancelled)));
    }
}
