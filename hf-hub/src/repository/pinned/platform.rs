//! Anonymous platform resolution. A signed CDN URL lives only for this attempt.
use reqwest::{Client, StatusCode, Url, header};
use serde_json::json;

use super::PinnedFile;
use super::routing::{OFFSET, SAMPLE, bounded, request};
use crate::transfer;

const LFS: &str = "application/vnd.git-lfs+json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
pub enum Platform {
    ModelScope,
    GitCode,
    Modelers,
}

/// A trusted mapping supplied by the caller. The sample covers 64 KiB starting at 8 MiB.
#[derive(Clone, Copy, serde::Deserialize)]
pub struct PlatformFile<'a> {
    pub platform: Platform,
    pub repo: &'a str,
    pub revision: &'a str,
    pub filename: &'a str,
    pub sample_sha256: &'a str,
}

impl Platform {
    fn accepts(self, url: &Url) -> bool {
        let host = match self {
            Self::ModelScope => "cdn-lfs-cn-1.modelscope.cn",
            Self::GitCode => "lfs-ai-cdn.gitcode.com",
            Self::Modelers => "cdn.modelers.cn",
        };
        url.scheme() == "https"
            && url.host_str() == Some(host)
            && url.port().is_none()
            && url.username().is_empty()
            && url.password().is_none()
            && url.fragment().is_none()
    }
}

impl PlatformFile<'_> {
    fn endpoint(&self) -> Option<Url> {
        let (owner, name) = self.repo.split_once('/')?;
        if !crate::cache::storage::is_commit_hash(self.revision)
            || ![owner, name].into_iter().chain(self.filename.split('/')).all(|p| {
                !matches!(p, "" | "." | "..") && p.bytes().all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
            })
        {
            return None;
        }
        let repo = self.repo;
        let rev = self.revision;
        let path = self.filename;
        let url = match self.platform {
            Platform::ModelScope => format!("https://modelscope.cn/models/{repo}/resolve/{rev}/{path}"),
            Platform::GitCode => format!("https://gitcode.com/hf_mirrors/{repo}.git/info/lfs/objects/batch"),
            Platform::Modelers => format!("https://modelers.cn/api/v1/file/{repo}/{rev}/media/{path}"),
        };
        Url::parse(&url).ok()
    }

    pub(super) async fn resolve(&self, http: &Client, file: PinnedFile<'_>) -> Option<Url> {
        let endpoint = self.endpoint()?;
        let url = if self.platform == Platform::GitCode {
            // The LFS object is pinned by oid and length, independently of the mirror branch tip.
            let response = http
                .post(endpoint)
                .header(header::ACCEPT, LFS)
                .header(header::CONTENT_TYPE, LFS)
                .json(&json!({"operation":"download", "transfers":["basic"],
                    "objects":[{"oid":file.sha256,"size":file.size}]}))
                .send()
                .await
                .ok()?;
            if response.status() != StatusCode::OK {
                return None;
            }
            lfs_url(&bounded(response).await?, file)?
        } else {
            let response = request(http, endpoint, OFFSET, OFFSET + SAMPLE as u64 - 1).await?;
            if !response.status().is_redirection() {
                return None;
            }
            Url::parse(&transfer::body_url(&response).ok()?).ok()?
        };
        self.platform.accepts(&url).then_some(url)
    }
}

fn lfs_url(body: &[u8], file: PinnedFile<'_>) -> Option<Url> {
    let object: serde_json::Value = serde_json::from_slice(body).ok()?;
    let [entry] = object["objects"].as_array()?.as_slice() else {
        return None;
    };
    if entry["oid"] != file.sha256 || entry["size"].as_u64()? != file.size || entry.get("error").is_some() {
        return None;
    }
    Url::parse(entry["actions"]["download"]["href"].as_str()?).ok()
}

#[cfg(test)]
mod tests {
    use super::super::tests::FILE;
    use super::*;
    #[test]
    fn constrain_platform_routes_and_lfs_identity() {
        let route = PlatformFile {
            platform: Platform::ModelScope,
            repo: "a/b",
            revision: FILE.revision,
            filename: "model/weights.onnx",
            sample_sha256: FILE.sha256,
        };
        assert!(route.endpoint().unwrap().path().ends_with("/model/weights.onnx"));
        assert!(
            PlatformFile {
                filename: "../escape",
                ..route
            }
            .endpoint()
            .is_none()
        );
        assert!(
            PlatformFile {
                revision: "main",
                ..route
            }
            .endpoint()
            .is_none()
        );
        let target = "https://lfs-ai-cdn.gitcode.com/file?expires=123";
        let mut payload = json!({"objects":[{"oid":FILE.sha256,"size":3,"actions":{"download":{"href":target}}}]});
        assert!(Platform::GitCode.accepts(&lfs_url(payload.to_string().as_bytes(), FILE).unwrap()));
        payload["objects"][0]["size"] = json!(4);
        assert!(lfs_url(payload.to_string().as_bytes(), FILE).is_none());
        payload["objects"][0]["size"] = json!(3);
        payload["objects"][0]["oid"] = json!("another");
        assert!(lfs_url(payload.to_string().as_bytes(), FILE).is_none());
        for bad in [
            "http://lfs-ai-cdn.gitcode.com",
            "https://lfs-ai-cdn.gitcode.com.example.org",
            "https://user@lfs-ai-cdn.gitcode.com",
            "https://lfs-ai-cdn.gitcode.com:8443",
            "https://cdn.modelers.cn",
        ] {
            assert!(!Platform::GitCode.accepts(&Url::parse(bad).unwrap()));
        }
    }
}
