use freesound_api::Client;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

pub struct Request {
    pub head: String,
    pub body: String,
}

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
    let (base_url, handle) = serve_full(responses).await;
    let heads = tokio::spawn(async move {
        handle
            .await
            .unwrap()
            .into_iter()
            .map(|request| request.head)
            .collect()
    });
    (base_url, heads)
}

pub async fn serve_full(
    responses: Vec<(&'static str, String)>,
) -> (String, JoinHandle<Vec<Request>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let handle = tokio::spawn(async move {
        let mut requests = Vec::new();
        for (status, body) in responses {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut raw = Vec::new();
            let mut chunk = [0u8; 1024];
            let boundary = |raw: &[u8]| {
                raw.windows(4)
                    .position(|window| window == b"\r\n\r\n")
                    .map(|position| position + 4)
            };
            while boundary(&raw).is_none() {
                let read = socket.read(&mut chunk).await.unwrap();
                if read == 0 {
                    break;
                }
                raw.extend_from_slice(&chunk[..read]);
            }
            let split = boundary(&raw).unwrap_or(raw.len());
            let head = String::from_utf8_lossy(&raw[..split]).into_owned();
            let length = header(&head, "content-length")
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(0);
            let mut request_body = raw[split..].to_vec();
            while request_body.len() < length {
                let read = socket.read(&mut chunk).await.unwrap();
                if read == 0 {
                    break;
                }
                request_body.extend_from_slice(&chunk[..read]);
            }
            requests.push(Request {
                head,
                body: String::from_utf8_lossy(&request_body).into_owned(),
            });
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
