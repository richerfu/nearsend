//! LocalSend v2 and v3 differ in registration metadata, but acknowledge files
//! the same way. Keep one upload loop and address UI updates by selection index.
use crate::core::send_target::DeviceEndpoint;
use crate::state::send_selection_state::SendSelectionItem;
use futures_util::stream;
use localsend::{
    http::{
        dto::{PrepareUploadResponseDto, RegisterDto},
        state::ClientInfo,
    },
    model::transfer::FileDto,
};
use reqwest::{Client, StatusCode};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    io,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use tokio::{
    io::AsyncReadExt,
    sync::{mpsc::UnboundedSender, oneshot},
};
use tokio_util::sync::CancellationToken;

const REGISTER_TIMEOUT: Duration = Duration::from_secs(5);
const PREPARE_TIMEOUT: Duration = Duration::from_secs(120);
const UPLOAD_IDLE_TIMEOUT: Duration = Duration::from_secs(60);

pub enum SendEvent {
    Pin {
        invalid: bool,
        reply: oneshot::Sender<Option<String>>,
    },
    Accepted(Vec<bool>),
    Progress {
        index: usize,
        bytes: u64,
        speed: u64,
    },
    Acknowledged(usize),
}

#[derive(Debug, thiserror::Error)]
pub enum SendError {
    #[error("已取消发送。")]
    Cancelled,
    #[error("对方已拒绝本次传输请求。")]
    Declined,
    #[error("对方当前正忙，请稍后重试。")]
    Busy,
    #[error("PIN 尝试次数过多，请稍后再试。")]
    Attempts,
    #[error("无法读取“{0}”，请检查文件和访问权限后重新选择。")]
    Read(String),
    #[error("“{0}”已发生变化，请重新选择。")]
    Changed(String),
    #[error("连接超时，请检查网络后重试。")]
    Timeout,
    #[error("无法连接接收设备，请确认对方在线且地址和端口正确。")]
    Unreachable,
    #[error("传输中断，请检查网络后重试。")]
    Network,
    #[error("接收端返回异常状态（{0}）。")]
    Response(StatusCode),
    #[error("无法识别接收端的响应，请检查对方版本。")]
    InvalidResponse,
}

impl From<reqwest::Error> for SendError {
    fn from(error: reqwest::Error) -> Self {
        if error.is_timeout() {
            Self::Timeout
        } else if error.is_connect() {
            Self::Unreachable
        } else if error.is_decode() {
            Self::InvalidResponse
        } else {
            Self::Network
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Peer {
    alias: String,
    version: Option<String>,
    device_model: Option<String>,
    device_type: Option<String>,
    token: Option<String>,
    fingerprint: Option<String>,
}

impl From<Peer> for ClientInfo {
    fn from(peer: Peer) -> Self {
        Self {
            alias: peer.alias,
            version: peer.version.unwrap_or_else(|| "1.0".into()),
            device_model: peer.device_model,
            device_type: peer.device_type.and_then(|kind| {
                serde_json::from_value(Value::String(kind.to_ascii_uppercase())).ok()
            }),
            token: peer.fingerprint.or(peer.token).unwrap_or_default(),
        }
    }
}

fn registration(info: &RegisterDto, v2: bool) -> Value {
    let mut wire = json!(info);
    if v2 {
        let fields = wire
            .as_object_mut()
            .expect("RegisterDto serializes to an object");
        fields.remove("token");
        fields.remove("hasWebInterface");
        fields.insert("fingerprint".into(), json!(info.token));
        fields.insert("protocol".into(), json!(info.protocol.as_str()));
        fields.insert("download".into(), json!(false));
        if let Some(kind) = fields.get_mut("deviceType") {
            *kind = json!(kind.as_str().unwrap_or_default().to_ascii_lowercase());
        }
    }
    wire
}

pub struct SendJob {
    pub target: DeviceEndpoint,
    pub sender: RegisterDto,
    pub client: Client,
    pub events: UnboundedSender<SendEvent>,
    pub cancel: CancellationToken,
}

struct Session {
    base: String,
    id: Option<String>,
    peer: Option<ClientInfo>,
    https: bool,
}

impl SendJob {
    pub async fn run(
        &self,
        files: &[(String, SendSelectionItem)],
    ) -> Result<Option<(ClientInfo, bool)>, SendError> {
        let mut session = Session {
            base: String::new(),
            id: None,
            peer: None,
            https: false,
        };
        let result = tokio::select! {
            biased;
            _ = self.cancel.cancelled() => Err(SendError::Cancelled),
            result = self.transfer(files, &mut session) => result,
        };
        if result.is_err()
            && (session.id.is_some() || matches!(result, Err(SendError::Cancelled)))
            && !session.base.is_empty()
        {
            let mut request = self.client.post(format!("{}/cancel", session.base));
            if let Some(id) = &session.id {
                request = request.query(&[("sessionId", id)]);
            }
            // A stopped receiver must not keep the progress page spinning.
            let _ = request.timeout(Duration::from_secs(2)).send().await;
        }
        result.map(|()| session.peer.map(|peer| (peer, session.https)))
    }

    async fn transfer(
        &self,
        files: &[(String, SendSelectionItem)],
        session: &mut Session,
    ) -> Result<(), SendError> {
        let message_only = files.len() == 1 && files[0].1.text_content.is_some();
        let mut offered = HashMap::new();
        for (id, file) in files {
            offered.insert(
                id,
                FileDto {
                    id: id.clone(),
                    file_name: if file.text_content.is_some() {
                        "message.txt".into()
                    } else {
                        file.name.clone()
                    },
                    size: file.size,
                    file_type: file.file_type.clone(),
                    sha256: None,
                    metadata: None,
                    preview: if message_only {
                        file.text_content.clone()
                    } else {
                        None
                    },
                },
            );
        }
        let mut last_error = SendError::Unreachable;
        for &scheme in self.target.schemes() {
            let address = format!(
                "{}://{}:{}/api/localsend",
                scheme, self.target.ip, self.target.port
            );
            session.https = scheme == "https";
            for version in ["v2", "v3"] {
                session.base = format!("{address}/{version}");
                let info = registration(&self.sender, version == "v2");
                // Registration is optional on some receivers. Only try another
                // transport when this one cannot establish a connection.
                match self
                    .client
                    .post(format!("{}/register", session.base))
                    .timeout(REGISTER_TIMEOUT)
                    .json(&info)
                    .send()
                    .await
                {
                    Ok(res) if res.status().is_success() => {
                        if let Ok(peer) = res.json::<Peer>().await {
                            session.peer = Some(peer.into());
                        }
                    }
                    Err(error) if error.is_connect() || error.is_timeout() => {
                        last_error = error.into();
                        if version == "v3" {
                            return Err(last_error);
                        }
                        break;
                    }
                    _ => {}
                }
                let payload = json!({"info":info,"files":offered});
                let response = match self.prepare(&session.base, &payload, message_only).await {
                    Ok(Some(response)) => response,
                    Ok(None) => {
                        let _ = self.events.send(SendEvent::Acknowledged(0));
                        return Ok(());
                    }
                    Err(
                        SendError::Response(
                            StatusCode::NOT_FOUND
                            | StatusCode::METHOD_NOT_ALLOWED
                            | StatusCode::BAD_REQUEST
                            | StatusCode::NOT_IMPLEMENTED,
                        )
                        | SendError::InvalidResponse,
                    ) if version == "v2" => continue,
                    Err(error) => return Err(error),
                };
                if response.files.keys().any(|id| !offered.contains_key(id)) {
                    return Err(SendError::InvalidResponse);
                }
                session.id = Some(response.session_id.clone());
                let _ = self.events.send(SendEvent::Accepted(
                    files
                        .iter()
                        .map(|(id, _)| response.files.contains_key(id))
                        .collect(),
                ));
                for (index, (id, file)) in files.iter().enumerate() {
                    let Some(token) = response.files.get(id) else {
                        continue;
                    };
                    let request = self
                        .client
                        .post(format!("{}/upload", session.base))
                        .query(&[
                            ("sessionId", &response.session_id),
                            ("fileId", id),
                            ("token", token),
                        ])
                        .header(reqwest::header::CONTENT_TYPE, &file.file_type)
                        .header(reqwest::header::CONTENT_LENGTH, file.size);
                    upload(request, index, file, &self.events).await?;
                    let _ = self.events.send(SendEvent::Acknowledged(index));
                }
                return Ok(());
            }
        }
        Err(last_error)
    }

    async fn prepare(
        &self,
        base: &str,
        payload: &Value,
        message_only: bool,
    ) -> Result<Option<PrepareUploadResponseDto>, SendError> {
        let mut pin: Option<String> = None;
        loop {
            let mut request = self
                .client
                .post(format!("{base}/prepare-upload"))
                .timeout(PREPARE_TIMEOUT)
                .json(payload);
            if let Some(pin) = &pin {
                request = request.query(&[("pin", pin)]);
            }
            let res = request.send().await?;
            match res.status() {
                StatusCode::UNAUTHORIZED => {
                    let (reply, rx) = oneshot::channel();
                    let _ = self.events.send(SendEvent::Pin {
                        invalid: pin.is_some(),
                        reply,
                    });
                    pin = Some(rx.await.ok().flatten().ok_or(SendError::Cancelled)?);
                }
                StatusCode::FORBIDDEN => return Err(SendError::Declined),
                StatusCode::CONFLICT => return Err(SendError::Busy),
                StatusCode::TOO_MANY_REQUESTS => return Err(SendError::Attempts),
                StatusCode::NO_CONTENT if message_only => return Ok(None),
                StatusCode::NO_CONTENT => return Err(SendError::Response(StatusCode::NO_CONTENT)),
                status if status.is_success() => return Ok(Some(res.json().await?)),
                status => return Err(SendError::Response(status)),
            }
        }
    }
}

// Stream from the actual open handle. Never turn an open/read error or an
// unexpected EOF into a successful end of the request body.
async fn upload(
    request: reqwest::RequestBuilder,
    index: usize,
    item: &SendSelectionItem,
    events: &UnboundedSender<SendEvent>,
) -> Result<(), SendError> {
    let _ = events.send(SendEvent::Progress {
        index,
        bytes: 0,
        speed: 0,
    });
    let (activity, mut tick) = tokio::sync::watch::channel(());
    let read_failed = Arc::new(AtomicBool::new(false));
    let request = if let Some(text) = &item.text_content {
        request.body(text.clone())
    } else {
        let file = tokio::fs::File::open(&item.path)
            .await
            .map_err(|_| SendError::Read(item.name.clone()))?;
        let meta = file
            .metadata()
            .await
            .map_err(|_| SendError::Read(item.name.clone()))?;
        let size = item.size;
        if !meta.is_file() || meta.len() != size {
            return Err(SendError::Changed(item.name.clone()));
        }
        let started = Instant::now();
        // A stalled HTTP body must not keep the UI channel alive after cancellation.
        let progress = events.downgrade();
        let failure = read_failed.clone();
        let pulse = activity.clone();
        let body = stream::try_unfold((file, 0u64, started), move |(mut file, sent, last)| {
            let (progress, failure, pulse) = (progress.clone(), failure.clone(), pulse.clone());
            async move {
                if sent == size {
                    return Ok(None);
                }
                let mut chunk = vec![0; (size - sent).min(64 * 1024) as usize];
                let n = match file.read(&mut chunk).await {
                    Ok(0) => Err(io::Error::from(io::ErrorKind::UnexpectedEof)),
                    other => other,
                }
                .inspect_err(|_| failure.store(true, Ordering::Release))?;
                chunk.truncate(n);
                let bytes = sent + n as u64;
                let now = Instant::now();
                let last = if now.duration_since(last) >= Duration::from_millis(100)
                    || bytes == size
                {
                    let speed = (bytes as f64 / started.elapsed().as_secs_f64().max(0.001)) as u64;
                    if let Some(events) = progress.upgrade() {
                        let _ = events.send(SendEvent::Progress {
                            index,
                            bytes,
                            speed,
                        });
                    }
                    let _ = pulse.send(());
                    now
                } else {
                    last
                };
                Ok::<_, io::Error>(Some((chunk, (file, bytes, last))))
            }
        });
        request.body(reqwest::Body::wrap_stream(body))
    };
    let response = request.send();
    tokio::pin!(response);
    // Bound stalls without imposing a total deadline on a large upload.
    let result = loop {
        tokio::select! {
            res = &mut response => break res,
            _ = tick.changed() => continue,
            _ = tokio::time::sleep(UPLOAD_IDLE_TIMEOUT) => return Err(SendError::Timeout),
        }
    };
    if read_failed.load(Ordering::Acquire) {
        return Err(SendError::Read(item.name.clone()));
    }
    let status = result?.status();
    if !status.is_success() {
        return Err(SendError::Response(status));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
