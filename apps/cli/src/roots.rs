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
            if let Some(supervisor) = supervisor_in(exe_dir) {
                if matches!(supervisor, SupervisorKind::Packaged(_)) {
                    return Roots::from_parts(
                        data_root,
                        Some(exe_dir.to_path_buf()),
                        Some(supervisor),
                    );
                }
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
    use super::{canonical, supervisor_in};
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
}
