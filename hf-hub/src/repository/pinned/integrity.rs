//! Git hashes cover an object header. LFS hashes cover just the content.
use std::path::Path;

use sha1::Sha1;
use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;

use super::{Attempt, Phase, PinnedFile, Sample, hex};
use crate::error::HFResult;

enum GitBlob {
    Sha1(Sha1),
    Sha256(Sha256),
}

impl GitBlob {
    fn new(id: &str, size: u64) -> Self {
        let header = format!("blob {size}\0");
        if id.len() == 40 {
            Self::Sha1(Sha1::new().chain_update(header))
        } else {
            Self::Sha256(Sha256::new().chain_update(header))
        }
    }
    fn update(&mut self, chunk: &[u8]) {
        match self {
            Self::Sha1(hash) => hash.update(chunk),
            Self::Sha256(hash) => hash.update(chunk),
        }
    }
    fn matches(self, id: &str) -> bool {
        match self {
            Self::Sha1(hash) => hex(&hash.finalize()) == id,
            Self::Sha256(hash) => hex(&hash.finalize()) == id,
        }
    }
}

pub(super) async fn verify(path: &Path, file: PinnedFile<'_>, git: Option<&str>, attempt: &Attempt) -> HFResult<bool> {
    let mut input = tokio::fs::File::open(path).await?;
    if input.metadata().await?.len() != file.size {
        return Ok(false);
    }
    let mut digest = Sha256::new();
    let mut object = git.map(|id| GitBlob::new(id, file.size));
    let mut buf = vec![0; 1024 * 1024];
    let mut verified = 0;
    loop {
        (attempt.observe)(Sample {
            phase: Phase::Verifying,
            covered: file.size,
            durable: file.size,
            verified,
            network: attempt.payload(),
            ..attempt.sample
        });
        let n = input.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        verified += n as u64;
        if verified > file.size {
            return Ok(false);
        }
        digest.update(&buf[..n]);
        if let Some(git) = object.as_mut() {
            git.update(&buf[..n]);
        }
    }
    Ok(verified == file.size
        && hex(&digest.finalize()) == file.sha256
        && object.is_none_or(|obj| git.is_some_and(|id| obj.matches(id))))
}
