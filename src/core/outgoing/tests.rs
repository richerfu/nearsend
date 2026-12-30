use super::*;
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{body::Incoming, server::conn::http1, service::service_fn, Request, Response};
use hyper_util::rt::TokioIo;
use localsend::{http::dto::ProtocolType, model::discovery::DeviceType};
use std::{convert::Infallible, net::Ipv4Addr};
use tokio::{
    net::TcpListener,
    sync::mpsc::{unbounded_channel, UnboundedReceiver},
};

struct Step(&'static str, u16, Value);
type Trace = tokio::task::JoinHandle<Vec<(String, Bytes)>>;

async fn receiver(steps: Vec<Step>) -> (SendJob, UnboundedReceiver<SendEvent>, Trace) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = tokio::spawn(async move {
        let mut trace = Vec::new();
        for Step(path, status, body) in steps {
            let (socket, _) = tokio::time::timeout(Duration::from_secs(5), listener.accept())
                .await
                .unwrap()
                .unwrap();
            let (tx, mut rx) = unbounded_channel();
            let service = service_fn(move |request: Request<Incoming>| {
                let tx = tx.clone();
                let body = body.clone();
                async move {
                    assert_eq!(request.uri().path(), format!("/api/localsend/{path}"));
                    let url = request.uri().to_string();
                    let bytes = request.into_body().collect().await.unwrap().to_bytes();
                    tx.send((url, bytes)).unwrap();
                    Ok::<_, Infallible>(
                        Response::builder()
                            .status(status)
                            .header("connection", "close")
                            .body(Full::new(if status == 204 {
                                Bytes::new()
                            } else {
                                Bytes::from(body.to_string())
                            }))
                            .unwrap(),
                    )
                }
            });
            http1::Builder::new()
                .serve_connection(TokioIo::new(socket), service)
                .await
                .unwrap();
            trace.push(rx.recv().await.unwrap());
        }
        trace
    });
    let (events, rx) = unbounded_channel();
    let job = SendJob {
        client: Client::builder().no_proxy().build().unwrap(),
        sender: RegisterDto {
            alias: "sender".into(),
            version: "2.1".into(),
            device_model: None,
            device_type: Some(DeviceType::Mobile),
            token: "sender-id".into(),
            port: 53317,
            protocol: ProtocolType::Https,
            has_web_interface: false,
        },
        target: DeviceEndpoint::discovered(Ipv4Addr::LOCALHOST.to_string(), port, false),
        events,
        cancel: CancellationToken::new(),
    };
    (job, rx, server)
}

fn text(id: &str) -> (String, SendSelectionItem) {
    (id.into(), SendSelectionItem::from_text(id.into()))
}

fn register() -> Step {
    Step(
        "v2/register",
        200,
        json!({"alias":"receiver","fingerprint":"peer","deviceType":"desktop"}),
    )
}

#[tokio::test]
async fn only_receiver_selected_items_are_sent_and_acknowledged() {
    let (job, mut rx, trace) = receiver(vec![
        register(),
        Step(
            "v2/prepare-upload",
            200,
            json!({"sessionId":"test","files":{"b":"ok"}}),
        ),
        Step("v2/upload", 200, json!({})),
    ])
    .await;
    let peer = job.run(&[text("a"), text("b")]).await.unwrap().unwrap();
    assert_eq!(peer.0.token, "peer");
    assert!(!peer.1);
    assert!(matches!(rx.try_recv(),Ok(SendEvent::Accepted(mask)) if mask==[false,true]));
    assert!(matches!(
        rx.try_recv(),
        Ok(SendEvent::Progress {
            index: 1,
            bytes: 0,
            speed: 0
        })
    ));
    assert!(matches!(rx.try_recv(), Ok(SendEvent::Acknowledged(1))));
    assert!(rx.try_recv().is_err());
    let requests = trace.await.unwrap();
    let info: Value = serde_json::from_slice(&requests[0].1).unwrap();
    assert_eq!(info["protocol"], "https");
    assert_eq!(info["fingerprint"], "sender-id");
    assert_eq!(info["deviceType"], "mobile");
    assert!(requests[2].0.contains("fileId=b"));
    assert_eq!(requests[2].1, "b");
}

#[tokio::test]
async fn v3_fallback_keeps_the_transport_and_cancelling_pin_stops_before_upload() {
    let (job, mut events, trace) = receiver(vec![
        register(),
        Step("v2/prepare-upload", 404, json!({})),
        Step("v3/register", 200, json!({"alias":"peer","token":"id"})),
        Step("v3/prepare-upload", 401, json!({})),
        Step("v3/cancel", 200, json!({})),
    ])
    .await;
    let pin = tokio::spawn(async move {
        let Some(SendEvent::Pin { invalid, reply }) = events.recv().await else {
            panic!("expected PIN request")
        };
        assert!(!invalid);
        reply.send(None).unwrap();
    });
    assert!(matches!(
        job.run(&[text("hello")]).await,
        Err(SendError::Cancelled)
    ));
    pin.await.unwrap();
    let requests = trace.await.unwrap();
    let info: Value = serde_json::from_slice(&requests[2].1).unwrap();
    assert_eq!(info["protocol"], "HTTPS");
    assert_eq!(info["token"], "sender-id");
}

#[tokio::test]
async fn refusal_busy_and_pin_limit_are_terminal() {
    for status in [403, 409, 429] {
        let (job, mut events, trace) = receiver(vec![
            register(),
            Step("v2/prepare-upload", status, json!({})),
        ])
        .await;
        let err = job.run(&[text("one")]).await.unwrap_err();
        assert!(matches!(
            (status, err),
            (403, SendError::Declined) | (409, SendError::Busy) | (429, SendError::Attempts)
        ));
        assert!(events.try_recv().is_err());
        trace.await.unwrap();
    }
}

#[tokio::test]
async fn missing_file_is_not_a_network_error_and_no_upload_is_started() {
    let (job, mut events, trace) = receiver(vec![
        register(),
        Step(
            "v2/prepare-upload",
            200,
            json!({"sessionId":"xyz","files":{"one":"ok"}}),
        ),
        Step("v2/cancel", 200, json!({})),
    ])
    .await;
    let mut file = text("one");
    let tmp = tempfile::tempdir().unwrap();
    file.1.path = crate::core::send_path::SendPath::Local(tmp.path().join("gone"));
    file.1.text_content = None;
    assert!(matches!(job.run(&[file]).await, Err(SendError::Read(_))));
    while let Ok(event) = events.try_recv() {
        assert!(!matches!(event, SendEvent::Acknowledged(_)));
    }
    assert!(trace.await.unwrap()[2].0.contains("sessionId=xyz"));
}

#[tokio::test]
async fn no_content_only_acknowledges_a_text_message() {
    let (job, mut events, trace) =
        receiver(vec![register(), Step("v2/prepare-upload", 204, json!({}))]).await;
    job.run(&[text("hello")]).await.unwrap();
    assert!(matches!(events.try_recv(), Ok(SendEvent::Acknowledged(0))));
    trace.await.unwrap();
    let (job, _, trace) =
        receiver(vec![register(), Step("v2/prepare-upload", 204, json!({}))]).await;
    assert!(matches!(
        job.run(&[text("a"), text("b")]).await,
        Err(SendError::Response(StatusCode::NO_CONTENT))
    ));
    trace.await.unwrap();
}

#[tokio::test]
async fn connection_refusal_and_silent_receiver_have_distinct_errors() {
    let (mut job, _, server) = receiver(vec![]).await;
    server.await.unwrap();
    let socket = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = socket.local_addr().unwrap().port();
    job.target = DeviceEndpoint::discovered(Ipv4Addr::LOCALHOST.to_string(), port, true);
    drop(socket);
    assert!(matches!(
        job.run(&[text("file")]).await,
        Err(SendError::Unreachable)
    ));

    let silent = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    job.target = DeviceEndpoint::discovered(
        Ipv4Addr::LOCALHOST.to_string(),
        silent.local_addr().unwrap().port(),
        false,
    );
    job.client = Client::builder()
        .no_proxy()
        .read_timeout(Duration::from_millis(100))
        .build()
        .unwrap();
    let result = tokio::time::timeout(
        Duration::from_secs(2),
        job.prepare(
            &format!("http://{}", silent.local_addr().unwrap()),
            &json!({}),
            false,
        ),
    )
    .await
    .unwrap();
    assert!(matches!(result, Err(SendError::Timeout)));
}

#[tokio::test]
async fn later_failure_keeps_only_earlier_acknowledgements() {
    let (job, mut events, trace) = receiver(vec![
        register(),
        Step(
            "v2/prepare-upload",
            200,
            json!({"sessionId":"test","files":{"a":"first","b":"second","c":"third"}}),
        ),
        Step("v2/upload", 200, json!({})),
        Step("v2/upload", 500, json!({})),
        Step("v2/cancel", 200, json!({})),
    ])
    .await;
    assert!(matches!(
        job.run(&[text("a"), text("b"), text("c")]).await,
        Err(SendError::Response(StatusCode::INTERNAL_SERVER_ERROR))
    ));
    let mut completed = Vec::new();
    while let Ok(event) = events.try_recv() {
        if let SendEvent::Acknowledged(index) = event {
            completed.push(index);
        }
    }
    assert_eq!(completed, [0]);
    assert_eq!(trace.await.unwrap().len(), 5);
}

#[tokio::test]
async fn fallback_uploads_an_empty_and_a_multichunk_file_in_selection_order() {
    let (job, mut events, trace) = receiver(vec![
        register(),
        Step("v2/prepare-upload", 404, json!({})),
        Step(
            "v3/register",
            200,
            json!({"alias":"receiver","token":"peer"}),
        ),
        Step(
            "v3/prepare-upload",
            200,
            json!({"sessionId":"test","files":{"a":"first","b":"second"}}),
        ),
        Step("v3/upload", 200, json!({})),
        Step("v3/upload", 200, json!({})),
    ])
    .await;
    let dir = tempfile::tempdir().unwrap();
    let contents = vec![0x56; 135_000];
    let mut files = [text("a"), text("b")];
    for ((id, item), bytes) in files.iter_mut().zip([&[][..], &contents]) {
        let path = dir.path().join(&*id);
        std::fs::write(&path, bytes).unwrap();
        item.path = crate::core::send_path::SendPath::Local(path);
        item.text_content = None;
        item.size = bytes.len() as u64;
    }
    job.run(&files).await.unwrap();
    let requests = trace.await.unwrap();
    assert!(requests[4].1.is_empty());
    assert_eq!(requests[5].1, contents);
    let mut completed = Vec::new();
    while let Ok(event) = events.try_recv() {
        if let SendEvent::Acknowledged(index) = event {
            completed.push(index);
        }
    }
    assert_eq!(completed, [0, 1]);
}
