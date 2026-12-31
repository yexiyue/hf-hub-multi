//! Anonymous, manifest-bound file routes. A resolved CDN URL lives only for this attempt.
use std::path::Path;
use std::time::Duration;

use futures::stream::{FuturesUnordered, StreamExt, TryStreamExt};
use reqwest::{Client, Response, StatusCode, Url, header};
use sha2::{Digest, Sha256};

use super::platform::{Platform, PlatformFile};
use super::{Attempt, Phase, PinnedFile, hex};
use crate::HFClient;
use crate::error::{HFError, HFResult};
use crate::transfer::{self, ChunkStream, RangeError, RangeSource};

pub(super) const OFFSET: u64 = 8 * 1024 * 1024;
pub(super) const SAMPLE: usize = 64 * 1024;

/// A caller-approved source for the exact content in a pinned manifest.
/// URLs are intentionally omitted from progress and error messages.
#[derive(Clone, Copy)]
pub enum FileSource<'a> {
    /// Resolve a pinned file through a built-in platform adapter.
    Platform(PlatformFile<'a>),
    /// Fetch a final URL without redirects or Hub credentials. The sample
    /// is the SHA-256 of 64 KiB starting at file offset 8 MiB.
    Http { url: &'a str, sample_sha256: &'a str },
}

pub(super) const MAX_SOURCES: usize = 8;

impl FileSource<'_> {
    async fn probe(self, http: &Client, file: PinnedFile<'_>) -> Option<(Option<Platform>, Url)> {
        let _permit = transfer::permit().await.ok()?;
        let (platform, url, expected) = match self {
            Self::Platform(route) => (Some(route.platform), route.resolve(http, file).await?, route.sample_sha256),
            Self::Http { url, sample_sha256 } => {
                let url = Url::parse(url).ok()?;
                if !matches!(url.scheme(), "https" | "http")
                    || !url.username().is_empty()
                    || url.password().is_some()
                    || url.fragment().is_some()
                {
                    return None;
                }
                (None, url, sample_sha256)
            },
        };
        let end = OFFSET + SAMPLE as u64 - 1;
        let response = request(http, url.clone(), OFFSET, end).await?;
        if !valid(&response, OFFSET, end, file.size) {
            return None;
        }
        let data = bounded(response).await?;
        (data.len() == SAMPLE && hex(&Sha256::digest(data)) == expected).then_some((platform, url))
    }
}

pub(super) async fn bounded(mut response: Response) -> Option<Vec<u8>> {
    let mut data = Vec::new();
    while let Some(bytes) = response.chunk().await.ok()? {
        if bytes.len() > SAMPLE - data.len() {
            return None;
        }
        data.extend_from_slice(&bytes);
    }
    Some(data)
}

pub(super) async fn request(http: &Client, url: Url, start: u64, end: u64) -> Option<Response> {
    http.get(url)
        .header(header::ACCEPT_ENCODING, "identity")
        .header(header::RANGE, format!("bytes={start}-{end}"))
        .send()
        .await
        .ok()
}

fn valid(response: &Response, start: u64, end: u64, size: u64) -> bool {
    response.status() == StatusCode::PARTIAL_CONTENT
        && response.headers().get(header::CONTENT_ENCODING).is_none_or(|v| v == "identity")
        && response.content_length().is_none_or(|len| len == end - start + 1)
        && response
            .headers()
            .get(header::CONTENT_RANGE)
            .is_some_and(|v| v == format!("bytes {start}-{end}/{size}").as_str())
}

struct Source<'a> {
    index: usize,
    platform: Option<Platform>,
    client: &'a HFClient,
    http: &'a Client,
    url: Url,
    file: PinnedFile<'a>,
}

fn unavailable() -> HFError {
    HFError::malformed_response("candidate range unavailable")
}

impl RangeSource for Source<'_> {
    fn client(&self) -> &HFClient {
        self.client
    }
    fn total(&self) -> u64 {
        self.file.size
    }
    fn etag(&self) -> &str {
        self.file.sha256
    }

    async fn stream(&self, start: u64, end: u64) -> Result<ChunkStream, RangeError> {
        let response = request(self.http, self.url.clone(), start, end).await.ok_or_else(unavailable)?;
        // Never let an ignored Range invalidate another source's saved prefixes.
        if !valid(&response, start, end, self.file.size) {
            return Err(unavailable().into());
        }
        let mut offset = start;
        Ok(Box::pin(
            response
                .bytes_stream()
                .map_ok(move |bytes| {
                    let position = offset;
                    offset += bytes.len() as u64;
                    (position, bytes)
                })
                .map_err(|_| unavailable()),
        ))
    }
}

async fn attempt_source(source: &Source<'_>, path: &Path, attempt: &mut Attempt) -> HFResult<bool> {
    *attempt = attempt.begin(Phase::Http, false);
    attempt.sample.platform = source.platform;
    attempt.sample.source_index = Some(source.index);
    let result =
        transfer::download_observed(source, path, source.file.filename, &None, false, Some(attempt.clone())).await;
    if source.client.download_checkpoint_failed() {
        return Err(HFError::Io(std::io::Error::other("checkpoint failed")));
    }
    match result {
        Err(HFError::MalformedResponse { .. }) => Ok(false),
        other => other,
    }
}

pub(super) async fn download(
    client: &HFClient,
    file: PinnedFile<'_>,
    routes: &[FileSource<'_>],
    path: &Path,
    attempt: &mut Attempt,
) -> HFResult<bool> {
    if file.size < OFFSET + SAMPLE as u64 {
        return Ok(false);
    }
    let http = Client::builder()
        .user_agent(concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION")))
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(8))
        .read_timeout(Duration::from_secs(20))
        .build()?;
    let mut remaining = routes.iter().copied().enumerate().collect::<Vec<_>>();
    while !remaining.is_empty() {
        let Some((index, platform, url)) = select(&http, file, &mut remaining).await else {
            break;
        };
        tracing::debug!(?platform, "selected pinned source");
        if attempt_source(
            &Source {
                index,
                client,
                platform,
                http: &http,
                url,
                file,
            },
            path,
            attempt,
        )
        .await?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

async fn select(
    http: &Client,
    file: PinnedFile<'_>,
    remaining: &mut Vec<(usize, FileSource<'_>)>,
) -> Option<(usize, Option<Platform>, Url)> {
    let mut race = remaining
        .iter()
        .copied()
        .map(|(index, route)| async move {
            let result = tokio::time::timeout(Duration::from_secs(10), route.probe(http, file)).await;
            (index, result.ok().flatten())
        })
        .collect::<FuturesUnordered<_>>();
    while let Some((index, result)) = race.next().await {
        remaining.retain(|(id, _)| *id != index);
        if let Some((platform, url)) = result {
            return Some((index, platform, url));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::Ordering;

    use reqwest::{Client, Url};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::super::Sample;
    use super::super::tests::FILE;
    use super::{Attempt, Phase, Platform, Source, attempt_source};
    use crate::HFClient;
    async fn serve(range: &'static str, reply: &'static str) -> Url {
        let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = server.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut stream, _) = server.accept().await.unwrap();
            let mut bytes = Vec::new();
            while !bytes.ends_with(b"\r\n\r\n") {
                bytes.push(stream.read_u8().await.unwrap());
            }
            let request = String::from_utf8(bytes).unwrap().to_lowercase();
            assert!(request.contains(range));
            assert!(!request.contains("authorization:"));
            stream.write_all(reply.as_bytes()).await.unwrap();
        });
        Url::parse(&format!("http://{addr}/test")).unwrap()
    }

    #[tokio::test]
    async fn interrupted_platform_preserves_prefix_across_bad_range_and_new_host() {
        let tmp = tempfile::tempdir().unwrap();
        let part = tmp.path().join("weight.incomplete");
        let client = HFClient::builder().cache_dir(tmp.path()).maybe_token(None).build().unwrap();
        let http = Client::new();
        let mut attempt = Attempt {
            digest: FILE.sha256.into(),
            identity: "same-file".into(),
            network: Default::default(),
            sample: Sample {
                source_index: None,
                platform: None,
                phase: Phase::Connecting,
                attempt: 0,
                network: None,
                covered: 0,
                durable: 0,
                verified: 0,
                output_timeout: false,
            },
            observe: Arc::new(|_| {}),
        };
        let mut source = Source {
            index: 0,
            platform: Some(Platform::ModelScope),
            client: &client,
            http: &http,
            file: FILE,
            url: serve(
                "bytes=0-2",
                "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-2/3\r\nConnection: close\r\n\r\na",
            )
            .await,
        };
        assert!(!attempt_source(&source, &part, &mut attempt).await.unwrap());
        assert_eq!(std::fs::read(&part).unwrap(), b"a");
        source.url = serve("bytes=1-2", "HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nxxx").await;
        assert!(!attempt_source(&source, &part, &mut attempt).await.unwrap());
        assert_eq!(std::fs::read(&part).unwrap(), b"a");
        source.url = serve(
            "bytes=1-2",
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 1-2/3\r\nContent-Length: 2\r\n\r\nbc",
        )
        .await;
        assert!(attempt_source(&source, &part, &mut attempt).await.unwrap());
        assert_eq!(attempt.sample.attempt, 3);
        assert_eq!(attempt.sample.platform, Some(Platform::ModelScope));
        assert_eq!(attempt.begin(Phase::Http, false).sample.platform, None);
        assert_eq!(attempt.payload(), Some(2));
        assert_eq!(std::fs::read(&part).unwrap(), b"abc");
        client.inner.checkpoint_failed.store(true, Ordering::Relaxed);
        assert!(attempt_source(&source, &part, &mut attempt).await.is_err());
    }
}
