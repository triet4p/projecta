#!/usr/bin/env python3
"""Installer-owned two-entry-point layout transaction.

The Windows installer keeps Desktop and the supervisor inside one
versioned package directory and installs the real CLI binary into a
stable sibling ``cli`` directory that is the only directory the
installer adds to the per-user (HKCU) ``PATH``. An
``active-package.json`` pointer beside the stable CLI names the active
package root; the CLI verifies the pointer's manifest and CLI digests
before trusting it. This module owns that activation as one
transaction: the previous CLI binary, pointer, and PATH entries are
restored exactly when any step fails, repeat installs never duplicate
the PATH entry, and uninstall removes the stable CLI side only when
the pointer (or an identical CLI digest) proves this package owns it.

The user PATH store is HKCU ``Environment\\Path`` in production. Tests
inject a JSON file store with the same ``read_entries``/``write_entries``
shape so nothing here touches the owner profile.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import sys
from collections.abc import Sequence
from pathlib import Path
from typing import Protocol

POINTER_NAME = "active-package.json"
CLI_EXE_NAME = "projecta.exe"
POINTER_FORMAT_VERSION = 1


class LayoutError(RuntimeError):
    """The layout transaction refused or failed; prior state is intact."""


class PathStore(Protocol):
    def read_entries(self) -> list[str]: ...

    def write_entries(self, entries: Sequence[str]) -> None: ...


def _sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def _norm(path: str | Path) -> str:
    """Case-insensitive comparable form, ``..`` segments collapsed."""
    return os.path.normcase(os.path.normpath(os.path.abspath(str(path))))


def _norm_entry(entry: str) -> str:
    return _norm(entry.strip().strip('"'))


def parse_path_entries(value: str) -> list[str]:
    return [part for part in value.split(";") if part.strip()]


def join_path_entries(entries: Sequence[str]) -> str:
    return ";".join(entries)


def add_path_entry(entries: Sequence[str], cli_dir: str | Path) -> list[str]:
    """Append ``cli_dir`` once; existing entries are preserved verbatim."""
    result = list(entries)
    wanted = _norm(cli_dir)
    if any(_norm_entry(entry) == wanted for entry in result):
        return result
    result.append(os.path.normpath(os.path.abspath(str(cli_dir))))
    return result


def remove_path_entry(entries: Sequence[str], cli_dir: str | Path) -> list[str]:
    wanted = _norm(cli_dir)
    return [entry for entry in entries if _norm_entry(entry) != wanted]


class JsonPathStore:
    """File-backed PATH store with the production store's shape (tests)."""

    def __init__(self, path: Path) -> None:
        self._path = path

    def read_entries(self) -> list[str]:
        if not self._path.is_file():
            return []
        document = json.loads(self._path.read_text(encoding="utf-8"))
        value = document.get("path", "") if isinstance(document, dict) else ""
        return parse_path_entries(value if isinstance(value, str) else "")

    def write_entries(self, entries: Sequence[str]) -> None:
        self._path.parent.mkdir(parents=True, exist_ok=True)
        _atomic_write(
            self._path,
            (json.dumps({"path": join_path_entries(entries)}) + "\n").encode("utf-8"),
        )


class RegistryUserPathStore:
    """HKCU ``Environment\\Path`` (REG_EXPAND_SZ, existing entries preserved)."""

    def read_entries(self) -> list[str]:
        import winreg

        try:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, "Environment") as key:
                value, _kind = winreg.QueryValueEx(key, "Path")
        except FileNotFoundError:
            return []
        return parse_path_entries(value if isinstance(value, str) else "")

    def write_entries(self, entries: Sequence[str]) -> None:
        import winreg

        with winreg.CreateKey(winreg.HKEY_CURRENT_USER, "Environment") as key:
            winreg.SetValueEx(key, "Path", 0, winreg.REG_EXPAND_SZ, join_path_entries(entries))
        _broadcast_environment_change()


def _broadcast_environment_change() -> None:  # pragma: no cover - Windows-only
    import ctypes

    try:
        result = ctypes.c_ssize_t()
        ctypes.windll.user32.SendMessageTimeoutW(  # type: ignore[attr-defined]
            -1, 0x001A, 0, "Environment", 2, 5000, ctypes.byref(result)
        )
    except Exception:  # noqa: BLE001, S110 - broadcast is best-effort; new shells re-read HKCU
        pass


def _atomic_write(destination: Path, data: bytes) -> None:
    temporary = destination.with_name(f".{destination.name}.tmp-{os.getpid()}")
    try:
        with temporary.open("wb") as stream:
            stream.write(data)
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temporary, destination)
    except BaseException:
        temporary.unlink(missing_ok=True)
        raise


def _read_pointer(cli_dir: Path) -> dict[str, object] | None:
    path = cli_dir / POINTER_NAME
    if not path.is_file():
        return None
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return None
    return document if isinstance(document, dict) else None


def pointer_package_root(cli_dir: Path) -> str | None:
    pointer = _read_pointer(cli_dir)
    if pointer is None:
        return None
    root = pointer.get("packageRoot")
    return root if isinstance(root, str) and root else None


def _restore_file(path: Path, data: bytes | None) -> None:
    if data is None:
        path.unlink(missing_ok=True)
    else:
        _atomic_write(path, data)


def install_layout(
    package_root: Path,
    cli_dir: Path,
    store: PathStore,
    *,
    manifest_sha256: str | None = None,
) -> dict[str, object]:
    """Activate ``package_root`` as the package behind the stable CLI.

    Copies the manifested ``cli/projecta.exe`` out of the package into
    the stable ``cli_dir``, writes the active-package pointer there,
    and adds ``cli_dir`` to the user PATH once. On any failure the
    previous CLI bytes, pointer bytes, and PATH entries are restored.
    """
    package_root = Path(os.path.abspath(package_root))
    cli_dir = Path(os.path.normpath(os.path.abspath(cli_dir)))
    source_cli = package_root / "cli" / CLI_EXE_NAME
    manifest_path = package_root / "runtime-manifest.json"
    if not source_cli.is_file() or source_cli.is_symlink():
        raise LayoutError("the package does not contain its manifested CLI binary.")
    if not manifest_path.is_file():
        raise LayoutError("the package runtime manifest is missing.")
    actual_manifest_sha256 = _sha256_file(manifest_path)
    if manifest_sha256 is not None and actual_manifest_sha256.casefold() != manifest_sha256.casefold():
        raise LayoutError("the package manifest digest does not match the pinned target digest.")
    try:
        manifest_document = json.loads(manifest_path.read_bytes())
    except (OSError, json.JSONDecodeError) as error:
        raise LayoutError("the package runtime manifest is not valid JSON.") from error
    projecta_version = manifest_document.get("projectaVersion") if isinstance(manifest_document, dict) else None
    if not isinstance(projecta_version, str) or not projecta_version:
        raise LayoutError("the package runtime manifest does not name its projectaVersion.")
    cli_bytes = source_cli.read_bytes()
    pointer: dict[str, object] = {
        "formatVersion": POINTER_FORMAT_VERSION,
        "projectaVersion": projecta_version,
        "packageRoot": str(package_root),
        "runtimeManifestSha256": actual_manifest_sha256,
        "cliSha256": _sha256_bytes(cli_bytes),
    }
    pointer_bytes = (json.dumps(pointer, indent=2) + "\n").encode("utf-8")

    cli_dir.mkdir(parents=True, exist_ok=True)
    stable_cli = cli_dir / CLI_EXE_NAME
    pointer_path = cli_dir / POINTER_NAME
    previous_cli = stable_cli.read_bytes() if stable_cli.is_file() else None
    previous_pointer = pointer_path.read_bytes() if pointer_path.is_file() else None
    previous_entries = store.read_entries()
    try:
        _atomic_write(stable_cli, cli_bytes)
        _atomic_write(pointer_path, pointer_bytes)
        updated = add_path_entry(previous_entries, cli_dir)
        if updated != previous_entries:
            store.write_entries(updated)
    except BaseException as error:
        rollback_errors: list[str] = []
        try:
            _restore_file(stable_cli, previous_cli)
        except OSError as restore_error:
            rollback_errors.append(f"CLI binary: {restore_error}")
        try:
            _restore_file(pointer_path, previous_pointer)
        except OSError as restore_error:
            rollback_errors.append(f"pointer: {restore_error}")
        try:
            store.write_entries(previous_entries)
        except Exception as restore_error:  # noqa: BLE001 - reported, not hidden
            rollback_errors.append(f"PATH: {restore_error}")
        detail = f" install-layout activation failed and was rolled back: {error}"
        if rollback_errors:
            detail += f"; rollback also failed for {'; '.join(rollback_errors)}"
        raise LayoutError(detail.strip()) from error
    return pointer


def uninstall_layout(package_root: Path, cli_dir: Path, store: PathStore) -> bool:
    """Remove the stable CLI side only when this package owns it.

    Ownership is the active-package pointer naming ``package_root``;
    with no usable pointer, an identical CLI digest in the stable slot
    and this package is the proof. A pointer naming another package
    (a newer install that superseded this one) leaves the CLI binary,
    pointer, and PATH entry untouched.
    """
    package_root = Path(os.path.abspath(package_root))
    cli_dir = Path(os.path.normpath(os.path.abspath(cli_dir)))
    stable_cli = cli_dir / CLI_EXE_NAME
    pointer = _read_pointer(cli_dir)
    owned = False
    if pointer is not None:
        pointed_root = pointer.get("packageRoot")
        owned = isinstance(pointed_root, str) and _norm(pointed_root) == _norm(package_root)
    elif stable_cli.is_file():
        package_cli = package_root / "cli" / CLI_EXE_NAME
        if package_cli.is_file():
            owned = _sha256_file(stable_cli) == _sha256_file(package_cli)
    if not owned:
        return False
    entries = store.read_entries()
    updated = remove_path_entry(entries, cli_dir)
    if updated != entries:
        store.write_entries(updated)
    (cli_dir / POINTER_NAME).unlink(missing_ok=True)
    stable_cli.unlink(missing_ok=True)
    return True


def _default_store(path_file: str | None) -> PathStore:
    if path_file is not None:
        return JsonPathStore(Path(path_file))
    if os.name != "nt":
        raise LayoutError("the registry user PATH store requires Windows; pass --path-store-file in tests.")
    return RegistryUserPathStore()


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Installer-owned Desktop/CLI layout transaction.")
    subparsers = parser.add_subparsers(dest="command", required=True)
    for name in ("install", "uninstall"):
        sub = subparsers.add_parser(name)
        sub.add_argument("--package-root", type=Path, required=True)
        sub.add_argument("--cli-dir", type=Path, required=True)
        sub.add_argument("--path-store-file", type=Path, default=None, help="test seam replacing HKCU PATH")
        if name == "install":
            sub.add_argument("--manifest-sha256", default=None)
    args = parser.parse_args(argv)
    try:
        store = _default_store(str(args.path_store_file) if args.path_store_file else None)
        if args.command == "install":
            pointer = install_layout(
                args.package_root,
                args.cli_dir,
                store,
                manifest_sha256=args.manifest_sha256,
            )
            print(f"active package: {pointer['packageRoot']}")
        else:
            owned = uninstall_layout(args.package_root, args.cli_dir, store)
            print(f"stable CLI removed: {str(owned).lower()}")
    except LayoutError as error:
        print(str(error), file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
