//! Installing an update over the running `Eddie.app`.
//!
//! The new app is unzipped beside the running one, checked (a valid
//! signature from the same Developer ID team, and Gatekeeper accepts it),
//! then swapped in by two renames. A failure at any step leaves the running
//! app where it was.

use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{Release, Version, RELEASES};

const DITTO: &str = "/usr/bin/ditto";
const CODESIGN: &str = "/usr/bin/codesign";
const SPCTL: &str = "/usr/sbin/spctl";
const PLIST_BUDDY: &str = "/usr/libexec/PlistBuddy";

static NEXT_STAGE: AtomicU64 = AtomicU64::new(1);

/// The `.app` this program runs from.
fn running_app() -> Result<PathBuf, String> {
    let exe = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .map_err(|error| format!("Couldn't find the running Eddie: {error}"))?;
    // Eddie.app/Contents/MacOS/eddie
    let app = exe
        .ancestors()
        .nth(3)
        .filter(|app| app.extension().is_some_and(|ext| ext == "app"))
        .ok_or_else(|| {
            format!("Eddie is not running from an app, so it does not update itself. Download it from {RELEASES}.")
        })?;
    if app.to_string_lossy().contains("/AppTranslocation/") {
        return Err(
            "Move Eddie to the Applications folder, open it from there, then update.".to_owned(),
        );
    }
    Ok(app.to_path_buf())
}

/// The Developer ID team and bundle identifier that signed `app`; none for an
/// ad hoc or invalid signature.
fn identity(app: &Path) -> Option<(String, String)> {
    let output = Command::new(CODESIGN)
        .args(["--display", "--verbose=2"])
        .arg(app)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stderr);
    let team = text
        .lines()
        .find_map(|line| line.strip_prefix("TeamIdentifier="))
        .map(str::trim)
        .filter(|team| !team.is_empty() && *team != "not set")?;
    let identifier = text
        .lines()
        .find_map(|line| line.strip_prefix("Identifier="))
        .map(str::trim)
        .filter(|id| !id.is_empty())?;
    Some((team.to_owned(), identifier.to_owned()))
}

/// The bundle's `CFBundleShortVersionString`, parsed as a release version.
fn bundle_version(app: &Path) -> Option<Version> {
    let output = Command::new(PLIST_BUDDY)
        .args(["-c", "Print :CFBundleShortVersionString"])
        .arg(app.join("Contents/Info.plist"))
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Version::parse(&String::from_utf8_lossy(&output.stdout))
}

/// Run `command`; when it fails, `refusal` is the status bar's sentence and
/// the tool's own words go to stderr.
fn run(command: &mut Command, refusal: &str) -> Result<(), String> {
    let output = command.output().map_err(|error| {
        eprintln!("eddie: update: {error}");
        refusal.to_owned()
    })?;
    if output.status.success() {
        return Ok(());
    }
    eprintln!(
        "eddie: update: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Err(refusal.to_owned())
}

/// Removes a folder when dropped, unless disarmed to preserve a backup.
struct Scratch(Option<PathBuf>);

impl Scratch {
    fn path(&self) -> &Path {
        self.0.as_deref().expect("scratch directory still active")
    }

    fn keep(&mut self) {
        self.0 = None;
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            let _ = std::fs::remove_dir_all(path);
        }
    }
}

pub fn install(release: &Release) -> Result<PathBuf, String> {
    install_over(running_app()?, release)
}

/// Install `release` in place of `app`.
pub(super) fn install_over(app: PathBuf, release: &Release) -> Result<PathBuf, String> {
    let file = release
        .macos_arm64
        .as_ref()
        .ok_or("This release has no Mac app.")?;
    let expected_version = Version::parse(&release.version)
        .ok_or("The update description has an invalid version. Nothing was installed.")?;
    let Some(expected_identity) = identity(&app) else {
        return Err(format!(
            "This Eddie was not signed by its publisher, so it does not update itself. Download Eddie {} from {RELEASES}.",
            release.version
        ));
    };
    let folder = app.parent().ok_or("The app has no folder.")?;
    // Beside the app, so the swap is a rename on one volume.
    let seq = NEXT_STAGE.fetch_add(1, Ordering::Relaxed);
    let stage_path = folder.join(format!(".Eddie-update-{}-{seq}", std::process::id()));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&stage_path)
        .map_err(|error| format!("Eddie can't write to {}: {error}", folder.display()))?;
    let mut stage = Scratch(Some(stage_path));
    let zip = stage.path().join("Eddie.zip");
    super::download(file, &zip)?;
    let unpacked = stage.path().join("unpacked");
    run(
        Command::new(DITTO)
            .args(["-x", "-k"])
            .arg(&zip)
            .arg(&unpacked),
        "Couldn't unpack the update. Nothing was installed.",
    )?;
    let new = unpacked.join("Eddie.app");
    run(
        Command::new(CODESIGN)
            .args(["--verify", "--deep", "--strict"])
            .arg(&new),
        "The update's signature is not valid. Nothing was installed.",
    )?;
    if identity(&new).as_ref() != Some(&expected_identity) {
        return Err(
            "The update was not signed by Eddie's publisher. Nothing was installed.".to_owned(),
        );
    }
    if bundle_version(&new) != Some(expected_version) {
        return Err(
            "The update's version does not match what was published. Nothing was installed."
                .to_owned(),
        );
    }
    run(
        Command::new(SPCTL)
            .args(["--assess", "--type", "execute"])
            .arg(&new),
        "macOS does not accept the update. Nothing was installed.",
    )?;
    let old = stage.path().join("previous.app");
    std::fs::rename(&app, &old)
        .map_err(|error| format!("Couldn't replace {}: {error}", app.display()))?;
    if let Err(error) = std::fs::rename(&new, &app) {
        if let Err(restore) = std::fs::rename(&old, &app) {
            stage.keep();
            return Err(format!(
                "Couldn't replace {}: {error} (previous app kept at {}: {restore})",
                app.display(),
                old.display()
            ));
        }
        return Err(format!("Couldn't replace {}: {error}", app.display()));
    }
    // The running program keeps its files open; the old app goes with the
    // stage folder.
    Ok(app)
}

/// Open `app` once process `pid` (this one) has left.
pub fn relaunch(app: &Path, project: Option<&Path>) -> std::io::Result<()> {
    // An empty untitled project goes away when its editor exits.
    let script = r#"while kill -0 "$1" 2>/dev/null; do sleep 0.2; done
if [ -f "$3" ]; then exec /usr/bin/open -a "$2" "$3"; else exec /usr/bin/open "$2"; fi"#;
    Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .arg("eddie-relaunch")
        .arg(std::process::id().to_string())
        .arg(app)
        .arg(project.map(Path::as_os_str).unwrap_or_default())
        .spawn()
        .map(drop)
}
