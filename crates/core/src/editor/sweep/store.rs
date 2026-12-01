//! Finished curations saved beside the settings file, one JSON file per
//! source. A result is restored only for the same path, size and
//! modification time, so an edited or replaced file is never matched.

use std::io::Write;
use std::path::{Path, PathBuf};

use openreel_media::NoiseProfile;
use serde_json::json;

use super::{SweepData, SweepStatus, TranscriptSegment};

const VERSION: u64 = 1;

/// Where curations live for this config: `<config dir>/curation`.
pub fn default_dir() -> Option<PathBuf> {
    Some(
        crate::editor::settings::config_path()?
            .parent()?
            .join("curation"),
    )
}

fn identity(path: &str) -> Option<(u64, u128)> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    Some((meta.len(), modified))
}

/// FNV-1a: stable across Rust releases, unlike `DefaultHasher`.
pub(crate) fn path_hash(path: &str) -> u64 {
    path.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn file_for(dir: &Path, path: &str) -> PathBuf {
    dir.join(format!("{:016x}.json", path_hash(path)))
}

/// Write a finished curation. Failures only cost a later re-curate.
pub fn save(dir: &Path, path: &str, data: &SweepData) -> Result<(), String> {
    let (size, modified) = identity(path).ok_or("Source file is unavailable")?;
    let body = json!({
        "version": VERSION,
        "path": path,
        "size": size,
        "modified": modified.to_string(),
        "data": data,
    });
    write_private(dir, &file_for(dir, path), &body)
}

/// Atomically replace `target` in `dir`, private from creation on Unix.
fn write_private(dir: &Path, target: &Path, body: &serde_json::Value) -> Result<(), String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT_TMP: AtomicU64 = AtomicU64::new(1);
    std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let seq = NEXT_TMP.fetch_add(1, Ordering::Relaxed);
    let temporary = target.with_extension(format!("{}.{seq}.tmp", std::process::id()));
    let result = (|| -> std::io::Result<()> {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        // Transcripts are private like the settings file.
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&temporary)?;
        file.write_all(body.to_string().as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&temporary, target)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    result.map_err(|error| error.to_string())
}

/// The saved curation for this exact file, if one exists.
pub fn load(dir: &Path, path: &str) -> Option<SweepData> {
    let (size, modified) = identity(path)?;
    let raw = std::fs::read(file_for(dir, path)).ok()?;
    let mut value: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    if value["version"].as_u64() != Some(VERSION)
        || value["path"].as_str() != Some(path)
        || value["size"].as_u64() != Some(size)
        || value["modified"].as_str() != Some(modified.to_string().as_str())
    {
        return None;
    }
    let mut data: SweepData = serde_json::from_value(value["data"].take()).ok()?;
    (data.status == SweepStatus::Ready).then(|| {
        data.note = format!("{} Restored from a saved curation.", data.note.trim())
            .trim()
            .to_owned();
        data
    })
}

/// Shots detected in a source for edit-check strips, beside its curation
/// (`<hash>.shots.json`), so a restart does not decode the file again.
pub fn save_shots(dir: &Path, path: &str, shots: &[(f64, f64)]) -> Result<(), String> {
    let (size, modified) = identity(path).ok_or("Source file is unavailable")?;
    let body = json!({
        "version": VERSION,
        "path": path,
        "size": size,
        "modified": modified.to_string(),
        "shots": shots,
    });
    write_private(
        dir,
        &file_for(dir, path).with_extension("shots.json"),
        &body,
    )
}

/// Saved shots for this exact file (same path, size and modification time).
pub fn load_shots(dir: &Path, path: &str) -> Option<Vec<(f64, f64)>> {
    let (size, modified) = identity(path)?;
    let raw = std::fs::read(file_for(dir, path).with_extension("shots.json")).ok()?;
    let mut value: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    if value["version"].as_u64() != Some(VERSION)
        || value["path"].as_str() != Some(path)
        || value["size"].as_u64() != Some(size)
        || value["modified"].as_str() != Some(modified.to_string().as_str())
    {
        return None;
    }
    serde_json::from_value(value["shots"].take())
        .ok()
        .filter(|shots: &Vec<(f64, f64)>| !shots.is_empty())
}

/// A finished transcript beside the file's curation (`<hash>.transcript.json`),
/// so a file is transcribed once. `source` names the provider and model.
pub fn save_transcript(
    dir: &Path,
    path: &str,
    segments: &[TranscriptSegment],
    source: &str,
) -> Result<(), String> {
    let (size, modified) = identity(path).ok_or("Source file is unavailable")?;
    let body = json!({
        "version": VERSION,
        "path": path,
        "size": size,
        "modified": modified.to_string(),
        "source": source,
        "segments": segments,
    });
    write_private(
        dir,
        &file_for(dir, path).with_extension("transcript.json"),
        &body,
    )
}

/// The saved transcript of this exact file and its source, if any.
pub fn load_transcript(dir: &Path, path: &str) -> Option<(Vec<TranscriptSegment>, String)> {
    let (size, modified) = identity(path)?;
    let raw = std::fs::read(file_for(dir, path).with_extension("transcript.json")).ok()?;
    let mut value: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    if value["version"].as_u64() != Some(VERSION)
        || value["path"].as_str() != Some(path)
        || value["size"].as_u64() != Some(size)
        || value["modified"].as_str() != Some(modified.to_string().as_str())
    {
        return None;
    }
    let segments = serde_json::from_value(value["segments"].take()).ok()?;
    Some((
        segments,
        value["source"].as_str().unwrap_or("saved").to_owned(),
    ))
}

/// Waveform peaks beside the file's curation (`<hash>.peaks.json`), so a
/// file's sound is decoded once instead of on every import. `rate` is
/// peaks per second.
pub fn save_peaks(dir: &Path, path: &str, rate: u32, peaks: &[f32]) -> Result<(), String> {
    let (size, modified) = identity(path).ok_or("Source file is unavailable")?;
    let body = json!({
        "version": VERSION,
        "path": path,
        "size": size,
        "modified": modified.to_string(),
        "rate": rate,
        "peaks": peaks,
    });
    write_private(
        dir,
        &file_for(dir, path).with_extension("peaks.json"),
        &body,
    )
}

/// The saved peaks of this exact file at `rate` peaks per second, if any.
pub fn load_peaks(dir: &Path, path: &str, rate: u32) -> Option<Vec<f32>> {
    let (size, modified) = identity(path)?;
    let raw = std::fs::read(file_for(dir, path).with_extension("peaks.json")).ok()?;
    let mut value: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    if value["version"].as_u64() != Some(VERSION)
        || value["path"].as_str() != Some(path)
        || value["size"].as_u64() != Some(size)
        || value["modified"].as_str() != Some(modified.to_string().as_str())
        || value["rate"].as_u64() != Some(u64::from(rate))
    {
        return None;
    }
    serde_json::from_value(value["peaks"].take())
        .ok()
        .filter(|peaks: &Vec<f32>| !peaks.is_empty())
}

/// A file's measured background noise beside its curation
/// (`<hash>.noise.json`), so a file is measured once.
pub fn save_noise(dir: &Path, path: &str, profile: &NoiseProfile) -> Result<(), String> {
    let (size, modified) = identity(path).ok_or("Source file is unavailable")?;
    let body = json!({
        "version": VERSION,
        "path": path,
        "size": size,
        "modified": modified.to_string(),
        "profile": profile,
    });
    write_private(
        dir,
        &file_for(dir, path).with_extension("noise.json"),
        &body,
    )
}

/// The saved noise of this exact file, if any.
pub fn load_noise(dir: &Path, path: &str) -> Option<NoiseProfile> {
    let (size, modified) = identity(path)?;
    let raw = std::fs::read(file_for(dir, path).with_extension("noise.json")).ok()?;
    let mut value: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    if value["version"].as_u64() != Some(VERSION)
        || value["path"].as_str() != Some(path)
        || value["size"].as_u64() != Some(size)
        || value["modified"].as_str() != Some(modified.to_string().as_str())
    {
        return None;
    }
    serde_json::from_value(value["profile"].take()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Saved shots come back for the same file and not after it changes.
    #[test]
    fn detected_shots_restore_only_for_the_unchanged_file() {
        let dir = std::env::temp_dir().join(format!("openreel_shots_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("clip.mp4");
        std::fs::write(&source, b"pictures").unwrap();
        let source = source.to_str().unwrap();
        let store = dir.join("store");
        let shots = vec![(0.0, 3.43), (3.43, 10.7)];
        assert_eq!(load_shots(&store, source), None);
        save_shots(&store, source, &shots).unwrap();
        assert_eq!(load_shots(&store, source), Some(shots));
        // Its curation file is a different one.
        assert!(load(&store, source).is_none());
        std::fs::write(source, b"other pictures").unwrap();
        assert_eq!(
            load_shots(&store, source),
            None,
            "a changed file is rescanned"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Saved peaks come back bit for bit, and only for the same file and rate.
    #[test]
    fn waveform_peaks_restore_exactly_for_the_unchanged_file() {
        let dir = std::env::temp_dir().join(format!("eddie_peaks_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("talk.wav");
        std::fs::write(&source, b"sound").unwrap();
        let source = source.to_str().unwrap();
        let store = dir.join("store");
        let peaks = vec![0.0, 0.1, 1.0 / 3.0, 0.999_999_9, f32::MIN_POSITIVE];
        assert_eq!(load_peaks(&store, source, 50), None);
        save_peaks(&store, source, 50, &peaks).unwrap();
        assert_eq!(load_peaks(&store, source, 50), Some(peaks));
        assert_eq!(load_peaks(&store, source, 100), None, "another rate");
        std::fs::write(source, b"other sound").unwrap();
        assert_eq!(load_peaks(&store, source, 50), None, "a changed file");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
