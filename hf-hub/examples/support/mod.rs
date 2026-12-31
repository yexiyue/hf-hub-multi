//! Published metadata for one public file. Applications supply their own mappings.
use hf_hub::repository::pinned::{FileSource, PinnedFile, Platform, PlatformFile};
pub const NANO: PinnedFile<'static> = PinnedFile {
    revision: "6aa02b01e445cc585582cf0ba480bc3ea6c8dd68",
    filename: "model-00001-of-00001.safetensors",
    size: 87922568,
    sha256: "34d9880d805eecb21bde975202b1c256dbd0eb98c8680b9d3aeffd2bc6ac2f67",
    git_blob: None,
};

pub fn sources() -> [FileSource<'static>; 3] {
    [
        (
            Platform::ModelScope,
            "openmoss/MOSS-Audio-Tokenizer-Nano",
            "69915402104d7b86c89867be84e677bc173d5714",
        ),
        (Platform::GitCode, "OpenMOSS-Team/MOSS-Audio-Tokenizer-Nano", NANO.revision),
        (
            Platform::Modelers,
            "OpenMOSS-Team/MOSS-Audio-Tokenizer-Nano",
            "c27915992c6a61e192c9468078e86e2ab1bdbec6",
        ),
    ]
    .map(|(platform, repo, revision)| {
        FileSource::Platform(PlatformFile {
            platform,
            repo,
            revision,
            filename: NANO.filename,
            sample_sha256: "bb613e30a99d43c4e750d8ecf11e6a37da0612bb114522fcf9f135fa1d9e07c3",
        })
    })
}

pub fn client() -> hf_hub::HFResult<hf_hub::HFClient> {
    let cache = std::env::var_os("HF_HUB_CACHE")
        .map(std::path::PathBuf::from)
        .unwrap_or(std::env::current_dir()?.join(".cache/huggingface/hub"));
    hf_hub::HFClient::builder().cache_dir(cache).maybe_token(None).build()
}
