#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]
//! Download engine: parallel queue, resume, retry, checksum verification, mirror fallback, cancel.

use futures_util::{stream, StreamExt};
use sha1::{Digest, Sha1};
use sha2::{Sha256, Sha512};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use tokio_util::sync::CancellationToken;

#[derive(Debug, thiserror::Error)]
pub enum DownloadError {
    #[error("cancelled")]
    Cancelled,
    #[error("{path}: {reason}")]
    Failed { path: String, reason: String },
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("http client: {0}")]
    Client(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hash {
    Sha1(String),
    Sha256(String),
    Sha512(String),
}

impl Hash {
    fn expected(&self) -> &str {
        match self {
            Hash::Sha1(h) | Hash::Sha256(h) | Hash::Sha512(h) => h,
        }
    }
}

/// One file to fetch. `urls` is tried in order, so extra entries are mirrors.
#[derive(Debug, Clone)]
pub struct Job {
    pub urls: Vec<String>,
    pub dest: PathBuf,
    pub hash: Option<Hash>,
    pub size: Option<u64>,
}

impl Job {
    pub fn new(url: impl Into<String>, dest: impl Into<PathBuf>) -> Job {
        Job {
            urls: vec![url.into()],
            dest: dest.into(),
            hash: None,
            size: None,
        }
    }
    pub fn sha1(mut self, h: impl Into<String>) -> Job {
        self.hash = Some(Hash::Sha1(h.into()));
        self
    }
    pub fn size(mut self, n: u64) -> Job {
        self.size = Some(n);
        self
    }
    pub fn mirror(mut self, url: impl Into<String>) -> Job {
        self.urls.push(url.into());
        self
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Progress {
    pub files_done: usize,
    pub files_total: usize,
    pub bytes_done: u64,
    /// Sum of known sizes. Zero for unknown sizes, so treat it as a lower bound.
    pub bytes_total: u64,
}

pub type OnProgress = Arc<dyn Fn(Progress) + Send + Sync>;

#[derive(Clone)]
pub struct Downloader {
    client: reqwest::Client,
    concurrency: usize,
    attempts: u32,
    cancel: CancellationToken,
}

impl Downloader {
    pub fn new(concurrency: usize, user_agent: &str) -> Result<Downloader, DownloadError> {
        let client = reqwest::Client::builder()
            .user_agent(user_agent)
            .connect_timeout(Duration::from_secs(15))
            .read_timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| DownloadError::Client(e.to_string()))?;
        Ok(Downloader {
            client,
            concurrency: concurrency.clamp(1, 64),
            attempts: 3,
            cancel: CancellationToken::new(),
        })
    }

    pub fn with_attempts(mut self, n: u32) -> Downloader {
        self.attempts = n.max(1);
        self
    }

    pub fn client(&self) -> &reqwest::Client {
        &self.client
    }

    /// Token that stops every running and queued job when cancelled.
    pub fn cancel_token(&self) -> CancellationToken {
        self.cancel.clone()
    }

    pub fn with_cancel(mut self, t: CancellationToken) -> Downloader {
        self.cancel = t;
        self
    }

    /// Fetch a small text or JSON document into memory.
    pub async fn get_text(&self, url: &str) -> Result<String, DownloadError> {
        let r = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|e| fail(url, e))?;
        let r = r.error_for_status().map_err(|e| fail(url, e))?;
        r.text().await.map_err(|e| fail(url, e))
    }

    pub async fn run(
        &self,
        jobs: Vec<Job>,
        on_progress: Option<OnProgress>,
    ) -> Result<(), DownloadError> {
        let total = jobs.len();
        let bytes_total: u64 = jobs.iter().filter_map(|j| j.size).sum();
        let done = Arc::new(AtomicUsize::new(0));
        let bytes = Arc::new(AtomicU64::new(0));
        let report = {
            let done = done.clone();
            let bytes = bytes.clone();
            move || {
                if let Some(cb) = &on_progress {
                    cb(Progress {
                        files_done: done.load(Ordering::Relaxed),
                        files_total: total,
                        bytes_done: bytes.load(Ordering::Relaxed),
                        bytes_total,
                    });
                }
            }
        };
        report();
        let mut results = stream::iter(jobs)
            .map(|job| {
                let me = self.clone();
                let bytes = bytes.clone();
                let report = report.clone();
                async move {
                    let r = me.fetch(&job, &bytes, &report).await;
                    (job, r)
                }
            })
            .buffer_unordered(self.concurrency);
        while let Some((_job, r)) = results.next().await {
            match r {
                Ok(()) => {
                    done.fetch_add(1, Ordering::Relaxed);
                    report();
                }
                Err(e) => {
                    self.cancel.cancel();
                    return Err(e);
                }
            }
        }
        Ok(())
    }

    async fn fetch(
        &self,
        job: &Job,
        bytes: &AtomicU64,
        report: &(impl Fn() + Clone),
    ) -> Result<(), DownloadError> {
        if let Some(parent) = job.dest.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        if verify_file(&job.dest, job.hash.as_ref(), job.size).await? {
            bytes.fetch_add(job.size.unwrap_or(0), Ordering::Relaxed);
            return Ok(());
        }
        let part = part_path(&job.dest);
        let mut last = String::from("no url");
        for url in &job.urls {
            for attempt in 0..self.attempts {
                if self.cancel.is_cancelled() {
                    return Err(DownloadError::Cancelled);
                }
                if attempt > 0 {
                    let wait = Duration::from_millis(250 * (1 << attempt.min(5)));
                    tokio::select! {
                        _ = tokio::time::sleep(wait) => {}
                        _ = self.cancel.cancelled() => return Err(DownloadError::Cancelled),
                    }
                }
                match self.attempt(url, &part, bytes, report).await {
                    Ok(()) => {
                        if verify_file(&part, job.hash.as_ref(), job.size).await?
                            || (job.hash.is_none() && job.size.is_none())
                        {
                            tokio::fs::rename(&part, &job.dest).await?;
                            return Ok(());
                        }
                        // Corrupt or truncated: start over, do not resume from bad bytes.
                        let _ = tokio::fs::remove_file(&part).await;
                        last = format!("{url}: checksum or size mismatch");
                    }
                    Err(DownloadError::Cancelled) => return Err(DownloadError::Cancelled),
                    Err(e) => {
                        last = format!("{url}: {e}");
                        if matches!(&e, DownloadError::Failed { reason, .. } if reason.starts_with("http 4"))
                        {
                            break; // a 4xx will not get better with a retry, go to the next mirror
                        }
                    }
                }
            }
        }
        Err(DownloadError::Failed {
            path: job.dest.display().to_string(),
            reason: last,
        })
    }

    async fn attempt(
        &self,
        url: &str,
        part: &Path,
        bytes: &AtomicU64,
        report: &impl Fn(),
    ) -> Result<(), DownloadError> {
        let have = tokio::fs::metadata(part)
            .await
            .map(|m| m.len())
            .unwrap_or(0);
        let mut req = self.client.get(url);
        if have > 0 {
            req = req.header("Range", format!("bytes={have}-"));
        }
        let resp = req.send().await.map_err(|e| fail(url, e))?;
        let status = resp.status();
        if status.as_u16() == 416 {
            // Already complete or the range is stale. Drop the part file and retry clean.
            let _ = tokio::fs::remove_file(part).await;
            return Err(DownloadError::Failed {
                path: url.into(),
                reason: "range not satisfiable".into(),
            });
        }
        if !status.is_success() {
            return Err(DownloadError::Failed {
                path: url.into(),
                reason: format!("http {}", status.as_u16()),
            });
        }
        let resumed = status.as_u16() == 206;
        let mut file = tokio::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(!resumed)
            .open(part)
            .await?;
        if resumed {
            file.seek(std::io::SeekFrom::End(0)).await?;
            bytes.fetch_add(have, Ordering::Relaxed);
        }
        let mut body = resp.bytes_stream();
        loop {
            let next = tokio::select! {
                n = body.next() => n,
                _ = self.cancel.cancelled() => return Err(DownloadError::Cancelled),
            };
            match next {
                Some(Ok(chunk)) => {
                    file.write_all(&chunk).await?;
                    bytes.fetch_add(chunk.len() as u64, Ordering::Relaxed);
                    report();
                }
                Some(Err(e)) => return Err(fail(url, e)),
                None => break,
            }
        }
        file.flush().await?;
        Ok(())
    }
}

fn fail(url: &str, e: reqwest::Error) -> DownloadError {
    DownloadError::Failed {
        path: url.into(),
        reason: e.without_url().to_string(),
    }
}

fn part_path(dest: &Path) -> PathBuf {
    let mut s = dest.as_os_str().to_owned();
    s.push(".part");
    PathBuf::from(s)
}

/// True when the file exists and matches the hash (or, with no hash, the size).
/// With neither a hash nor a size, existence is not proof, so this returns false.
pub async fn verify_file(
    path: &Path,
    hash: Option<&Hash>,
    size: Option<u64>,
) -> Result<bool, DownloadError> {
    let meta = match tokio::fs::metadata(path).await {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.into()),
    };
    if let Some(s) = size {
        if meta.len() != s {
            return Ok(false);
        }
    }
    match hash {
        Some(h) => Ok(hash_file(path, h).await?.eq_ignore_ascii_case(h.expected())),
        None => Ok(size.is_some()),
    }
}

async fn hash_file(path: &Path, kind: &Hash) -> Result<String, DownloadError> {
    let mut f = tokio::fs::File::open(path).await?;
    let mut buf = vec![0u8; 64 * 1024];
    match kind {
        Hash::Sha1(_) => {
            let mut h = Sha1::new();
            loop {
                let n = f.read(&mut buf).await?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            Ok(hex::encode(h.finalize()))
        }
        Hash::Sha256(_) => {
            let mut h = Sha256::new();
            loop {
                let n = f.read(&mut buf).await?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            Ok(hex::encode(h.finalize()))
        }
        Hash::Sha512(_) => {
            let mut h = Sha512::new();
            loop {
                let n = f.read(&mut buf).await?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            Ok(hex::encode(h.finalize()))
        }
    }
}

#[cfg(test)]
mod tests;
