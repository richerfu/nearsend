//! Drive an outgoing transfer from one snapshot of the current selection.

use super::*;
use crate::core::outgoing::{SendError, SendEvent, SendJob};
use localsend::http::dto::{ProtocolType, RegisterDto};
use send_state::RetrySelection;
use tokio_util::sync::CancellationToken;

impl HomePage {
    pub(super) fn execute_send(
        &mut self,
        target: DeviceEndpoint,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let selection = self.send_selection_state.read(cx);
        let attempt = RetrySelection {
            target,
            revision: selection.revision(),
            indices: (0..selection.items().len()).collect(),
        };
        self.start_attempt(attempt, window, cx);
    }

    fn start_attempt(
        &mut self,
        attempt: RetrySelection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let selection = self.send_selection_state.read(cx);
        let target = &attempt.target;
        let error = if self.send_state.active_send.is_some() {
            Some("正在发送中，请稍后再试。")
        } else if attempt.revision != selection.revision() {
            Some("发送列表已改变，请重新选择接收设备。")
        } else if attempt.indices.is_empty() {
            Some("请先选择要发送的内容。")
        } else if target.ip.trim().is_empty() || target.port == 0 {
            Some("接收设备地址或端口无效。")
        } else {
            None
        };
        if let Some(message) = error {
            self.open_simple_notice_dialog(message, window, cx);
            return;
        }
        let app = self.app_state.read(cx);
        let Some(info) = app.client_info.clone() else {
            self.open_simple_notice_dialog("本端设备信息尚未就绪，请稍后重试。", window, cx);
            return;
        };
        let Some(client) = app.cert.as_ref().and_then(|cert| cert.http_client().ok()) else {
            self.open_simple_notice_dialog("无法初始化本端设备身份，请稍后重试。", window, cx);
            return;
        };
        let runtime = app.tokio_handle.clone();
        let sender = RegisterDto {
            alias: info.alias,
            version: info.version,
            device_model: info.device_model,
            device_type: info.device_type,
            token: info.token,
            port: self.receive_state.server_port,
            protocol: if self.settings_state.encryption {
                ProtocolType::Https
            } else {
                ProtocolType::Http
            },
            has_web_interface: false,
        };
        let files: Vec<_> = attempt
            .indices
            .iter()
            .map(|&i| {
                (
                    uuid::Uuid::new_v4().to_string(),
                    selection.items()[i].clone(),
                )
            })
            .collect();
        let single = self.send_state.send_mode == SendMode::Single;
        let name = self
            .send_state
            .target_device
            .as_ref()
            .map(|peer| peer.alias.clone())
            .unwrap_or_else(|| format!("{}:{}", target.ip, target.port));
        let show_progress = files.iter().any(|(_, f)| f.text_content.is_none());
        let transfer = TransferInfo::sending(
            name,
            files
                .iter()
                .map(|(id, f)| FileTransferInfo {
                    file_id: id.clone(),
                    file_name: if f.text_content.is_some() {
                        "message.txt".into()
                    } else {
                        f.name.clone()
                    },
                    file_size: f.size,
                    bytes_transferred: 0,
                    status: TransferStatus::Pending,
                })
                .collect(),
        );
        self.transfer_state.update(cx, |state, cx| {
            state.current = Some(transfer);
            cx.notify();
        });
        let cancel = CancellationToken::new();
        self.send_state.active_send = Some(cancel.clone());
        self.send_state.retry = None;
        if show_progress {
            self.navigate_to(routes::TRANSFER_PROGRESS, cx);
            window.refresh();
        }

        let (events, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let job = SendJob {
            target: target.clone(),
            sender,
            client,
            events,
            cancel,
        };
        let handle = runtime.spawn(async move {
            let result = job.run(&files).await;
            (result, files)
        });
        let window_handle = window.window_handle();
        let home = cx.entity();
        cx.spawn(async move |_, cx| {
            while let Some(event) = rx.recv().await {
                let _ = window_handle.update(cx, |_, window, cx| {
                    home.update(cx, |this, cx| {
                        if let SendEvent::Pin { invalid, reply } = event {
                            this.open_send_pin_dialog(invalid, reply, window, cx);
                            return;
                        }
                        this.transfer_state.update(cx, |state, cx| {
                            let Some(transfer) = state.current.as_mut() else {
                                return;
                            };
                            match event {
                                SendEvent::Accepted(mask) => transfer.accepted(&mask),
                                SendEvent::Progress {
                                    index,
                                    bytes,
                                    speed,
                                } => transfer.progress(index, bytes, speed),
                                SendEvent::Acknowledged(index) => transfer.acknowledged(index),
                                SendEvent::Pin { .. } => unreachable!(),
                            }
                            cx.notify();
                        });
                        window.refresh();
                    });
                });
            }
            // All file acknowledgements have been applied before history and
            // retry indices are computed, including on a later file's failure.
            let outcome = handle.await;
            let _ = window_handle.update(cx, |_, window, cx| {
                home.update(cx, |this, cx| {
                    let (result, files) = outcome.unwrap_or_else(|err| {
                        log::error!("send task failed: {err}");
                        (Err(SendError::Network), Vec::new())
                    });
                    this.finish_send(attempt, single, files, result, window, cx);
                });
            });
        })
        .detach();
    }

    fn finish_send(
        &mut self,
        attempt: RetrySelection,
        single: bool,
        files: Vec<(String, SelectedFileInfo)>,
        result: Result<Option<(ClientInfo, bool)>, SendError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.send_state.active_send = None;
        let (status, notice) = match result {
            Ok(peer) => {
                if let Some((info, https)) = peer {
                    crate::core::discovery::register_passive_device(
                        crate::core::discovery::DiscoveredDevice {
                            info,
                            ip: attempt.target.ip.clone(),
                            port: attempt.target.port,
                            https,
                        },
                    );
                }
                (TransferStatus::Completed, None)
            }
            Err(SendError::Cancelled) => (TransferStatus::Cancelled, None),
            Err(SendError::Declined) => (
                TransferStatus::Declined,
                Some(SendError::Declined.to_string()),
            ),
            Err(error) => (TransferStatus::Failed, Some(error.to_string())),
        };
        let (device_name, statuses) = self.transfer_state.update(cx, |state, cx| {
            let transfer = state
                .current
                .as_mut()
                .expect("active send has a progress model");
            transfer.finish(status);
            cx.notify();
            (
                transfer.device_name.clone(),
                transfer
                    .files
                    .iter()
                    .map(|file| file.status)
                    .collect::<Vec<_>>(),
            )
        });
        let history = send_history(files, &statuses, device_name);
        self.history_state.update(cx, |state, cx| {
            state.add_batch(history);
            cx.notify();
        });
        self.send_state.retry = self.send_selection_state.update(cx, |state, cx| {
            let indices =
                state.finish_attempt(attempt.revision, &attempt.indices, &statuses, single);
            cx.notify();
            (!indices.is_empty()).then_some(RetrySelection {
                target: attempt.target,
                indices,
                revision: state.revision(),
            })
        });
        self.sync_selected_files_from_shared(cx);
        if let Some(text) = notice {
            self.open_simple_notice_dialog(&text, window, cx);
        }
        cx.notify();
        window.refresh();
    }

    pub(crate) fn poll_send_retry_event(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if crate::core::send_retry_events::take_send_retry_requested() {
            if let Some(attempt) = self.send_state.retry.clone() {
                self.start_attempt(attempt, window, cx);
            } else if self.send_state.active_send.is_none() {
                self.open_simple_notice_dialog("发送列表已改变，请重新选择接收设备。", window, cx);
            }
        }
    }

    pub(crate) fn poll_send_cancel_event(&mut self, window: &mut Window, _cx: &mut Context<Self>) {
        if crate::core::send_cancel_events::take_send_cancel_requested() {
            if let Some(cancel) = &self.send_state.active_send {
                cancel.cancel();
                window.refresh();
            }
        }
    }
}

fn send_history(
    files: Vec<(String, SelectedFileInfo)>,
    statuses: &[TransferStatus],
    device_name: String,
) -> Vec<HistoryEntry> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    files
        .into_iter()
        .zip(statuses)
        .filter(|(_, s)| matches!(s, TransferStatus::Completed | TransferStatus::Skipped))
        .map(|((_, file), &status)| {
            let text = file.text_content.is_some();
            HistoryEntry {
                id: uuid::Uuid::new_v4().to_string(),
                file_name: file.name,
                file_size: file.size,
                file_path: if text {
                    Default::default()
                } else {
                    file.path.history_path()
                },
                file_uri: file.source_uri,
                kind: if text {
                    HistoryEntryKind::Text
                } else {
                    HistoryEntryKind::File
                },
                text_content: file.text_content,
                direction: TransferDirection::Send,
                device_name: device_name.clone(),
                timestamp,
                status,
            }
        })
        .collect()
}
