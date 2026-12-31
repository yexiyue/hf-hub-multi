//! Downloads about 88 MB on first use. Set HF_HUB_CACHE to share an existing cache.
mod support;
use hf_hub::repository::pinned::Phase;
use support::{NANO, sources};
fn main() -> hf_hub::HFResult<()> {
    let client = hf_hub::HFClientSync::from_inner(support::client()?)?;
    let repo = client.model("OpenMOSS-Team", "MOSS-Audio-Tokenizer-Nano");
    let path = repo.download_verified(NANO, Default::default(), &sources(), |s| {
        if s.phase == Phase::Complete {
            eprintln!("Verified {} bytes in {} attempt(s), final platform {:?}.", s.verified, s.attempt, s.platform);
        }
    })?;
    println!("{}", path.display());
    Ok(())
}
