use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransferDirection {
    Send,
    Receive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransferStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Cancelled,
    Skipped,
    Declined,
}

impl TransferStatus {
    pub fn retryable(self) -> bool {
        matches!(self, Self::Failed | Self::Cancelled | Self::Declined)
    }

    pub fn active(self) -> bool {
        matches!(self, Self::Pending | Self::InProgress)
    }
}

#[derive(Debug, Clone)]
pub struct FileTransferInfo {
    pub file_id: String,
    pub file_name: String,
    pub file_size: u64,
    pub bytes_transferred: u64,
    pub status: TransferStatus,
}

impl FileTransferInfo {
    pub fn progress(&self) -> f64 {
        if self.status == TransferStatus::Completed {
            1.0
        } else if self.file_size == 0 {
            0.0
        } else {
            self.bytes_transferred as f64 / self.file_size as f64
        }
    }
}

#[derive(Clone)]
pub struct TransferInfo {
    pub id: String,
    pub device_name: String,
    pub status: TransferStatus,
    pub direction: TransferDirection,
    pub progress: f64,
    pub bytes_sent: u64,
    pub total_bytes: u64,
    pub file_name: String,
    pub speed_bytes_per_sec: u64,
    pub files: Vec<FileTransferInfo>,
}

/// Progress and acknowledgements are applied in order on the window's UI thread.
/// Only one outgoing job can be active per window. History owns past results.
#[derive(Default)]
pub struct TransferState {
    pub current: Option<TransferInfo>,
}

impl TransferState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot_latest_by_direction(
        &self,
        direction: TransferDirection,
    ) -> Option<TransferInfo> {
        self.current
            .as_ref()
            .filter(|t| t.direction == direction)
            .cloned()
    }
}

impl TransferInfo {
    pub fn sending(device_name: String, files: Vec<FileTransferInfo>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            device_name,
            direction: TransferDirection::Send,
            status: TransferStatus::Pending,
            progress: 0.0,
            bytes_sent: 0,
            total_bytes: files.iter().map(|f| f.file_size).sum(),
            file_name: String::new(),
            speed_bytes_per_sec: 0,
            files,
        }
    }

    pub fn accepted(&mut self, accepted: &[bool]) {
        self.status = TransferStatus::InProgress;
        for (file, &included) in self.files.iter_mut().zip(accepted) {
            if !included {
                file.status = TransferStatus::Skipped;
                self.total_bytes -= file.file_size;
            }
        }
    }

    pub fn progress(&mut self, index: usize, bytes: u64, speed: u64) {
        let file = &mut self.files[index];
        if !self.status.active() || !file.status.active() {
            return;
        }
        file.status = TransferStatus::InProgress;
        self.file_name.clone_from(&file.file_name);
        self.speed_bytes_per_sec = speed;
        self.bytes_sent -= file.bytes_transferred;
        file.bytes_transferred = bytes.min(file.file_size);
        self.bytes_sent += file.bytes_transferred;
        // Streaming all bytes does not imply the receiver acknowledged them.
        if self.total_bytes > 0 {
            self.progress = (self.bytes_sent as f64 / self.total_bytes as f64).min(0.99);
        }
    }

    pub fn acknowledged(&mut self, index: usize) {
        if !self.status.active() || !self.files[index].status.active() {
            return;
        }
        self.progress(index, self.files[index].file_size, 0);
        self.files[index].status = TransferStatus::Completed;
    }

    pub fn finish(&mut self, status: TransferStatus) {
        self.speed_bytes_per_sec = 0;
        self.file_name.clear();
        self.status = status;
        for file in &mut self.files {
            if file.status.active() {
                // Success is only ever recorded by acknowledged().
                file.status = if status == TransferStatus::Completed {
                    TransferStatus::Skipped
                } else {
                    status
                };
            }
        }
        if status.retryable() {
            // After an interruption only acknowledged bytes count as delivered.
            self.bytes_sent = self
                .files
                .iter()
                .filter(|file| file.status == TransferStatus::Completed)
                .map(|file| file.file_size)
                .sum();
            self.progress = if self.total_bytes == 0 {
                0.0
            } else {
                self.bytes_sent as f64 / self.total_bytes as f64
            };
        }
        if status == TransferStatus::Completed {
            if self
                .files
                .iter()
                .any(|f| f.status == TransferStatus::Completed)
            {
                self.progress = 1.0;
            } else {
                self.status = TransferStatus::Skipped;
            }
        }
    }

    pub fn title(&self) -> &'static str {
        match self.status {
            TransferStatus::Declined => "对方已拒绝",
            TransferStatus::Cancelled => "已取消",
            TransferStatus::Skipped => "全部已跳过",
            TransferStatus::Failed => "发送失败",
            TransferStatus::Completed
                if self
                    .files
                    .iter()
                    .any(|f| f.status == TransferStatus::Skipped) =>
            {
                "部分已发送"
            }
            TransferStatus::Completed => "发送完成",
            TransferStatus::Pending => "等待对方确认",
            TransferStatus::InProgress => "发送中",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TransferStatus::*;

    fn sending(sizes: &[u64]) -> TransferInfo {
        let files = sizes
            .iter()
            .enumerate()
            .map(|(i, &file_size)| FileTransferInfo {
                file_id: i.to_string(),
                file_name: format!("{i}.txt"),
                file_size,
                bytes_transferred: 0,
                status: Pending,
            })
            .collect();
        TransferInfo::sending("test receiver".into(), files)
    }

    #[test]
    fn terminal_status_replaces_waiting_rows_but_keeps_acknowledgements() {
        for status in [Declined, Cancelled, Failed] {
            let mut t = sending(&[15, 33, 10]);
            t.accepted(&[true, true, true]);
            t.acknowledged(0);
            t.progress(1, 33, 1000);
            t.finish(status);
            t.progress(2, 1, 50);
            assert!(t.status.retryable());
            assert_eq!(t.files[0].status, Completed);
            assert_eq!(t.files[1].status, status);
            assert_eq!(t.files[2].status, status);
            assert_eq!(t.speed_bytes_per_sec, 0);
            assert_eq!(t.progress, 15.0 / 58.0);
            assert_eq!(t.bytes_sent, 15);
        }
    }

    #[test]
    fn partial_selection_only_counts_accepted_bytes() {
        let mut t = sending(&[15, 33]);
        t.accepted(&[true, false]);
        t.acknowledged(0);
        t.finish(Completed);
        assert_eq!(t.total_bytes, 15);
        assert_eq!(t.progress, 1.0);
        assert_eq!(t.files[1].status, Skipped);
        assert_eq!(t.title(), "部分已发送");
        assert!(!t.status.retryable());
        let mut empty = sending(&[15, 33]);
        empty.accepted(&[false, false]);
        empty.finish(Completed);
        assert_eq!(empty.status, Skipped);
        assert_eq!(empty.progress, 0.0);
    }

    #[test]
    fn empty_file_needs_acknowledgement_to_show_one_hundred_percent() {
        let mut t = sending(&[0]);
        assert!(!t.status.retryable());
        t.accepted(&[true]);
        t.progress(0, 0, 0);
        assert_eq!(t.files[0].progress(), 0.0);
        t.acknowledged(0);
        t.finish(Completed);
        let mut state = TransferState::new();
        let id = t.id.clone();
        state.current = Some(t);
        let t = state
            .snapshot_latest_by_direction(TransferDirection::Send)
            .unwrap();
        assert_eq!(t.progress, 1.0);
        assert_eq!(t.files[0].progress(), 1.0);
        assert_eq!(t.id, id);
        assert_eq!(t.device_name, "test receiver");
        assert_eq!(t.files[0].file_id, "0");
        assert_eq!(t.title(), "发送完成");
        assert!(!t.status.retryable());
    }
}
