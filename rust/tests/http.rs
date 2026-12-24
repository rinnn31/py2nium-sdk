use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::mpsc,
    thread,
    time::Duration,
};

use py2nium_sdk::{Command, CommandHandler, Driver, Error, HttpHandler, Method};

const TIMEOUT: Duration = Duration::from_secs(3);

fn server() -> (TcpListener, u16) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    (listener, port)
}

fn receive(stream: TcpStream) -> (BufReader<TcpStream>, String, Vec<u8>) {
    stream.set_read_timeout(Some(TIMEOUT)).unwrap();
    let mut stream = BufReader::new(stream);
    let mut head = String::new();
    while !head.ends_with("\r\n\r\n") {
        assert_ne!(stream.read_line(&mut head).unwrap(), 0);
    }
    let length = head
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse().unwrap())
        })
        .unwrap_or(0);
    let mut body = vec![0; length];
    stream.read_exact(&mut body).unwrap();
    (stream, head, body)
}

fn ping() -> Command {
    Command {
        method: Method::Get,
        path: "/ping".into(),
        query: Vec::new(),
        body: None,
        timeout: TIMEOUT,
    }
}

#[test]
fn default_transport_pings_and_exposes_api_version() {
    let (listener, port) = server();
    let worker = thread::spawn(move || {
        let (mut stream, head, body) = receive(listener.accept().unwrap().0);
        assert!(head.starts_with("GET /py2nium/ping HTTP/1.1\r\n"));
        assert!(!head.to_ascii_lowercase().contains("content-type:"));
        assert!(body.is_empty());
        stream.get_mut().write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nContent-Type: text/plain\r\nX-Api-Version: test-build\r\n\r\npong").unwrap();
    });
    let driver = Driver::connect("127.0.0.1", port, TIMEOUT).unwrap();
    assert!(driver.ping().unwrap());
    assert_eq!(driver.api_version().as_deref(), Some("test-build"));
    worker.join().unwrap();
}

#[test]
fn http_handler_delivers_encoded_request_and_keeps_error_body_and_headers() {
    let (listener, port) = server();
    let worker = thread::spawn(move || {
        let (mut stream, head, body) = receive(listener.accept().unwrap().0);
        assert!(head.starts_with("POST /py2nium/elements/a%2Fb/text?q=a%20b&q=%2B HTTP/1.1\r\n"));
        assert!(
            head.to_ascii_lowercase()
                .contains("\r\ncontent-type: application/json\r\n")
        );
        assert_eq!(body, br#"{"text":"hello","isAppendMode":false}"#);
        stream.get_mut().write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 2\r\nX-Fixture: first\r\nX-Fixture: second\r\n\r\n\x00\xff").unwrap();
    });
    let response = HttpHandler::new("127.0.0.1", port)
        .unwrap()
        .execute(&Command {
            method: Method::Post,
            path: "/elements/a%2Fb/text".into(),
            query: vec![("q".into(), "a%20b".into()), ("q".into(), "%2B".into())],
            body: Some(br#"{"text":"hello","isAppendMode":false}"#.to_vec()),
            timeout: TIMEOUT,
        })
        .unwrap();
    assert_eq!(response.status, 500);
    assert_eq!(response.body, [0, 0xff]);
    assert_eq!(
        response
            .headers
            .iter()
            .filter(|(name, _)| name == "x-fixture")
            .map(|(_, value)| value.as_slice())
            .collect::<Vec<_>>(),
        [b"first".as_slice(), b"second".as_slice()]
    );
    worker.join().unwrap();
}

#[test]
fn http_handler_returns_redirect_without_following_it() {
    let (listener, port) = server();
    let worker = thread::spawn(move || {
        let (mut stream, _, _) = receive(listener.accept().unwrap().0);
        stream.get_mut().write_all(b"HTTP/1.1 307 Temporary Redirect\r\nLocation: /not-requested\r\nContent-Length: 0\r\n\r\n").unwrap();
    });
    let response = HttpHandler::new("127.0.0.1", port)
        .unwrap()
        .execute(&ping())
        .unwrap();
    assert_eq!(response.status, 307);
    worker.join().unwrap();
}

#[test]
fn http_handler_reports_connection_failure() {
    let (listener, port) = server();
    drop(listener);
    assert!(matches!(
        Driver::connect("127.0.0.1", port, TIMEOUT).unwrap().ping(),
        Err(Error::Transport(_))
    ));
}

#[test]
fn command_timeout_covers_body_reads() {
    let (listener, port) = server();
    let (release, wait) = mpsc::channel();
    let worker = thread::spawn(move || {
        let (mut stream, _, _) = receive(listener.accept().unwrap().0);
        stream
            .get_mut()
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\np")
            .unwrap();
        let _ = wait.recv_timeout(TIMEOUT);
    });
    let result = Driver::connect("127.0.0.1", port, Duration::from_millis(250))
        .unwrap()
        .ping();
    let _ = release.send(());
    worker.join().unwrap();
    assert!(
        matches!(result, Err(Error::Transport(error)) if error.0.kind() == std::io::ErrorKind::TimedOut)
    );
}
