use freesound_api::Client;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

pub fn client(base_url: &str, key: &str) -> Client {
    Client::new(key)
        .unwrap()
        .with_base_url(format!("{base_url}/apiv2"))
}

pub fn request_line(head: &str) -> &str {
    head.lines().next().unwrap()
}

pub fn target(head: &str) -> &str {
    request_line(head).split_whitespace().nth(1).unwrap()
}

pub fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

pub async fn serve(responses: Vec<(&'static str, String)>) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let handle = tokio::spawn(async move {
        let mut requests = Vec::new();
        for (status, body) in responses {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut head = Vec::new();
            let mut chunk = [0u8; 1024];
            while !head.ends_with(b"\r\n\r\n") {
                let read = socket.read(&mut chunk).await.unwrap();
                if read == 0 {
                    break;
                }
                head.extend_from_slice(&chunk[..read]);
            }
            requests.push(String::from_utf8_lossy(&head).into_owned());
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            socket.write_all(response.as_bytes()).await.unwrap();
        }
        requests
    });
    (base_url, handle)
}

pub fn ok(body: &str) -> (&'static str, String) {
    ("200 OK", body.to_string())
}

pub fn throttled() -> (&'static str, String) {
    (
        "429 Too Many Requests",
        r#"{"detail":"Request was throttled. Expected available in 1 seconds."}"#.to_string(),
    )
}
