//! Resolution of the exact data root, package root, and supervisor this
//! client is allowed to talk to.
//!
//! The data root is the per-user `<LOCALAPPDATA>/Projecta` directory unless
//! `PROJECTA_LAUNCHER_DATA_ROOT` stages another one. The package root comes
//! from the staged-package environment used by the supervisor tooling
//! (`PROJECTA_DESKTOP_PACKAGE_ROOT` or `PROJECTA_LAUNCHER_PACKAGE_ROOT`), from
//! a packaged supervisor sitting beside this executable, or—in a source
//! checkout—from the repository ancestor holding `scripts/projecta_local.py`.
//! When no package root can be resolved the data root still identifies the
//! runtime; identity checks that need a package root are then skipped rather
//! than invented (the same relaxation the source supervisor applies to its
//! process-image check outside a frozen build).
//! When the executable is the installed stable CLI in the per-user
//! `Programs\Projecta\cli` directory, an installer-written
//! `active-package.json` beside it names the active package root; the
//! pointer is trusted only when its version matches this client and
//! the package manifest (and manifested CLI copy, when present)
//! still hash to the pinned digests. Resolution never searches the
//! current directory or PATH for a package.

use std::path::{Path, PathBuf};

/// How the shared supervisor is launched for an explicit `runtime start`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupervisorKind {
    /// Packaged `ProjectaLocal.exe` inside the package root.
    Packaged(PathBuf),
    /// Source supervisor script inside a source checkout package root.
    Source { root: PathBuf, script: PathBuf },
}

#[derive(Debug, Clone)]
pub struct Roots {
    pub data_root: Option<PathBuf>,
    pub package_root: Option<PathBuf>,
    pub supervisor: Option<SupervisorKind>,
}

impl Roots {
    #[must_use]
    pub fn package_version() -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    pub(crate) fn from_parts(
        data_root: Option<PathBuf>,
        package_root: Option<PathBuf>,
        supervisor: Option<SupervisorKind>,
    ) -> Self {
        Self {
            data_root,
            package_root,
            supervisor,
        }
    }
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn supervisor_in(package_root: &Path) -> Option<SupervisorKind> {
    let packaged = package_root.join("ProjectaLocal.exe");
    if packaged.is_file() {
        return Some(SupervisorKind::Packaged(packaged));
    }
    let script = package_root.join("scripts").join("projecta_local.py");
    if script.is_file() {
        return Some(SupervisorKind::Source {
            root: package_root.to_path_buf(),
            script,
        });
    }
    None
}

/// Active package root named by the installer pointer beside the
/// stable CLI executable, after version and digest validation.
fn pointer_package_root(exe_dir: &Path) -> Option<PathBuf> {
    let raw = std::fs::read(exe_dir.join("active-package.json")).ok()?;
    let document: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    if document.get("formatVersion")?.as_i64()? != 1 {
        return None;
    }
    if document.get("projectaVersion")?.as_str()? != Roots::package_version() {
        return None;
    }
    let root = PathBuf::from(document.get("packageRoot")?.as_str()?);
    if !matches!(supervisor_in(&root), Some(SupervisorKind::Packaged(_))) {
        return None;
    }
    let manifest_sha256 = document.get("runtimeManifestSha256")?.as_str()?;
    let manifest = std::fs::read(root.join("runtime-manifest.json")).ok()?;
    if !crate::sha256::hex_digest(&manifest).eq_ignore_ascii_case(manifest_sha256) {
        return None;
    }
    if let Some(cli_sha256) = document
        .get("cliSha256")
        .and_then(serde_json::Value::as_str)
    {
        let cli_path = root.join("cli").join("projecta.exe");
        if cli_path.is_file() {
            let cli = std::fs::read(&cli_path).ok()?;
            if !crate::sha256::hex_digest(&cli).eq_ignore_ascii_case(cli_sha256) {
                return None;
            }
        }
    }
    Some(root)
}

/// Package root for the manifested CLI copy at `<package>\cli\projecta.exe`.
fn parent_package_root(exe_dir: &Path) -> Option<PathBuf> {
    let is_cli_dir = exe_dir
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("cli"));
    if !is_cli_dir {
        return None;
    }
    let parent = exe_dir.parent()?;
    if matches!(supervisor_in(parent), Some(SupervisorKind::Packaged(_))) {
        return Some(parent.to_path_buf());
    }
    None
}

fn source_ancestor(start: &Path) -> Option<PathBuf> {
    for ancestor in start.ancestors() {
        let script = ancestor.join("scripts").join("projecta_local.py");
        let runtime = ancestor.join("scripts").join("projecta_runtime.py");
        if script.is_file() && runtime.is_file() {
            return Some(ancestor.to_path_buf());
        }
    }
    None
}

/// Resolve roots from the environment and the executable's own layout.
#[must_use]
pub fn resolve() -> Roots {
    let data_root = env_path("PROJECTA_LAUNCHER_DATA_ROOT").or_else(|| {
        std::env::var_os("LOCALAPPDATA")
            .filter(|value| !value.is_empty())
            .map(|value| PathBuf::from(value).join("Projecta"))
    });

    if let Some(package_root) = env_path("PROJECTA_DESKTOP_PACKAGE_ROOT")
        .or_else(|| env_path("PROJECTA_LAUNCHER_PACKAGE_ROOT"))
    {
        let supervisor = supervisor_in(&package_root);
        return Roots::from_parts(data_root, Some(package_root), supervisor);
    }

    if let Ok(executable) = std::env::current_exe() {
        if let Some(exe_dir) = executable.parent() {
            if let Some(package_root) = pointer_package_root(exe_dir) {
                let supervisor = supervisor_in(&package_root);
                return Roots::from_parts(data_root, Some(package_root), supervisor);
            }
            if let Some(supervisor) = supervisor_in(exe_dir) {
                if matches!(supervisor, SupervisorKind::Packaged(_)) {
                    return Roots::from_parts(
                        data_root,
                        Some(exe_dir.to_path_buf()),
                        Some(supervisor),
                    );
                }
            }
            if let Some(package_root) = parent_package_root(exe_dir) {
                let supervisor = supervisor_in(&package_root);
                return Roots::from_parts(data_root, Some(package_root), supervisor);
            }
            if let Some(source_root) = source_ancestor(exe_dir) {
                let supervisor = supervisor_in(&source_root);
                return Roots::from_parts(data_root, Some(source_root), supervisor);
            }
        }
    }

    Roots::from_parts(data_root, None, None)
}

/// Canonical comparable form of a path (case-insensitive on Windows).
#[must_use]
pub fn canonical(path: &Path) -> Option<String> {
    let resolved = std::fs::canonicalize(path).ok()?;
    Some(resolved.to_string_lossy().to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::{canonical, parent_package_root, pointer_package_root, supervisor_in};
    use std::path::PathBuf;

    #[test]
    fn canonical_form_matches_a_path_with_itself() {
        let dir = std::env::temp_dir();
        let left = canonical(&dir);
        let right = canonical(&dir);
        assert_eq!(left, right);
        assert!(left.is_some());
    }

    #[test]
    fn missing_paths_have_no_canonical_form() {
        let missing = PathBuf::from("definitely-not-a-real-projecta-path-xyz");
        assert!(canonical(&missing).is_none());
        assert!(supervisor_in(&missing).is_none());
    }
    fn fake_package(label: &str) -> (PathBuf, PathBuf, String, String) {
        let base =
            std::env::temp_dir().join(format!("projecta-roots-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let package = base.join("1.0.1");
        let cli_dir = base.join("cli");
        std::fs::create_dir_all(package.join("cli")).expect("package cli dir");
        std::fs::create_dir_all(&cli_dir).expect("stable cli dir");
        std::fs::write(package.join("ProjectaLocal.exe"), b"supervisor").expect("supervisor");
        std::fs::write(package.join("cli").join("projecta.exe"), b"cli-bytes").expect("cli");
        let manifest = b"{\"projectaVersion\":\"1.0.1\"}\n";
        std::fs::write(package.join("runtime-manifest.json"), manifest).expect("manifest");
        let manifest_sha256 = crate::sha256::hex_digest(manifest);
        let cli_sha256 = crate::sha256::hex_digest(b"cli-bytes");
        (base, package, manifest_sha256, cli_sha256)
    }

    fn write_pointer(
        cli_dir: &std::path::Path,
        package: &std::path::Path,
        version: &str,
        manifest_sha256: &str,
        cli_sha256: &str,
    ) {
        let document = serde_json::json!({
            "formatVersion": 1,
            "projectaVersion": version,
            "packageRoot": package.to_string_lossy(),
            "runtimeManifestSha256": manifest_sha256,
            "cliSha256": cli_sha256,
        });
        std::fs::write(
            cli_dir.join("active-package.json"),
            serde_json::to_vec(&document).expect("pointer json"),
        )
        .expect("pointer file");
    }

    #[test]
    fn valid_pointer_resolves_the_active_package() {
        let (base, package, manifest_sha256, cli_sha256) = fake_package("valid");
        let cli_dir = base.join("cli");
        write_pointer(
            &cli_dir,
            &package,
            env!("CARGO_PKG_VERSION"),
            &manifest_sha256,
            &cli_sha256,
        );
        assert_eq!(pointer_package_root(&cli_dir), Some(package.clone()));
        assert_eq!(parent_package_root(&package.join("cli")), Some(package));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn pointer_with_tampered_manifest_or_cli_is_ignored() {
        let (base, package, manifest_sha256, cli_sha256) = fake_package("tampered");
        let cli_dir = base.join("cli");
        write_pointer(
            &cli_dir,
            &package,
            env!("CARGO_PKG_VERSION"),
            &manifest_sha256,
            &cli_sha256,
        );
        std::fs::write(package.join("runtime-manifest.json"), b"tampered").expect("rewrite");
        assert_eq!(pointer_package_root(&cli_dir), None);
        let _ = std::fs::remove_dir_all(&base);

        let (base, package, manifest_sha256, cli_sha256) = fake_package("clidigest");
        let cli_dir = base.join("cli");
        write_pointer(
            &cli_dir,
            &package,
            env!("CARGO_PKG_VERSION"),
            &manifest_sha256,
            &"0".repeat(64),
        );
        assert_eq!(pointer_package_root(&cli_dir), None);
        assert_eq!(cli_sha256.len(), 64);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn pointer_for_another_client_version_is_ignored() {
        let (base, package, manifest_sha256, cli_sha256) = fake_package("version");
        let cli_dir = base.join("cli");
        write_pointer(
            &cli_dir,
            &package,
            "0.0.0-other",
            &manifest_sha256,
            &cli_sha256,
        );
        assert_eq!(pointer_package_root(&cli_dir), None);
        assert_eq!(parent_package_root(&package), None);
        let _ = std::fs::remove_dir_all(&base);
    }
}
