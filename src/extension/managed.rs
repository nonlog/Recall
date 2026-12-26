use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

use anyhow::{Context, Result, bail};

use super::{
    extension_root, installed_binary_path, is_executable_file, load_installed_state, semver_key,
    validate_extension_name,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Capability {
    SessionTrash,
}

impl Capability {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::SessionTrash => "session_trash",
        }
    }

    pub(crate) const fn version(self) -> u32 {
        match self {
            Self::SessionTrash => 1,
        }
    }
}

fn validate_capability_name(name: &str) -> Result<()> {
    let mut bytes = name.bytes();
    let valid_start = bytes.next().is_some_and(|byte| byte.is_ascii_lowercase());
    let valid_rest =
        bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_');
    if !valid_start || !valid_rest || name.len() > 64 {
        bail!("invalid capability name: {name}");
    }
    Ok(())
}

pub(super) fn validate_capabilities(capabilities: &BTreeMap<String, u32>) -> Result<()> {
    for (name, &version) in capabilities {
        validate_capability_name(name)?;
        if version == 0 {
            bail!("capability '{name}' version must be at least 1");
        }
        if name == Capability::SessionTrash.as_str()
            && version != Capability::SessionTrash.version()
        {
            bail!("unsupported {name} capability version {version}; upgrade Recall");
        }
    }
    Ok(())
}

pub(super) fn capabilities_supported(capabilities: &BTreeMap<String, u32>) -> bool {
    validate_capabilities(capabilities).is_ok()
}

pub(crate) fn has_capability(capability: Capability) -> Result<bool> {
    has_capability_with_root(capability, &extension_root()?)
}

fn has_capability_with_root(capability: Capability, root: &Path) -> Result<bool> {
    Ok(resolve_capability_binary(capability, root)?.is_some())
}

pub(crate) fn run_session_trash(ids: &[String]) -> Result<()> {
    run_session_trash_with_root(ids, &extension_root()?)
}

fn run_session_trash_with_root(ids: &[String], root: &Path) -> Result<()> {
    if ids.is_empty() {
        return Ok(());
    }
    let Some(path) = resolve_capability_binary(Capability::SessionTrash, root)? else {
        bail!(
            "no installed extension provides capability '{}'; run recall ext install delete",
            Capability::SessionTrash.as_str()
        );
    };
    let mut args = Vec::with_capacity(ids.len() * 2);
    for id in ids {
        args.push(OsString::from("--id"));
        args.push(OsString::from(id));
    }
    let mut command = build_managed_command(&path, "delete", &args)?;
    command.stdin(Stdio::null());
    let output = command.output().with_context(|| format!("failed to run {}", path.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let trimmed = stderr.trim();
        if !trimmed.is_empty() {
            bail!("{trimmed}");
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let trimmed_out = stdout.trim();
        if !trimmed_out.is_empty() {
            bail!("{trimmed_out}");
        }
        bail!("session_trash provider exited with {}", output.status);
    }
    Ok(())
}

pub(crate) fn run_capability_subcommand(
    capability: Capability,
    subcommand: &str,
    args: &[OsString],
) -> Result<Option<ExitStatus>> {
    let root = extension_root()?;
    run_capability_subcommand_with_root(capability, subcommand, args, &root)
}

fn resolve_capability_binary(capability: Capability, root: &Path) -> Result<Option<PathBuf>> {
    let state = load_installed_state(root)?;
    let mut providers = Vec::new();
    for (ext_name, recorded) in &state.extensions {
        validate_extension_name(ext_name)?;
        semver_key(&recorded.version)?;
        let cached;
        let caps = if recorded.capabilities.is_empty() {
            cached = super::source::cached_capabilities(root, ext_name, &recorded.version)
                .unwrap_or_default();
            &cached
        } else {
            &recorded.capabilities
        };
        let matches_capability = if caps.is_empty() {
            capability == Capability::SessionTrash && ext_name == "delete"
        } else {
            caps.get(capability.as_str()) == Some(&capability.version())
        };
        if !matches_capability {
            continue;
        }
        let path = installed_binary_path(root, ext_name, &recorded.version);
        if is_executable_file(&path) {
            providers.push((ext_name.as_str(), path));
        }
    }
    if providers.len() > 1 {
        let names = providers.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", ");
        bail!(
            "multiple installed extensions provide capability '{}' ({names}); keep only one installed",
            capability.as_str()
        );
    }
    Ok(providers.into_iter().next().map(|(_, path)| path))
}

fn build_managed_command(path: &Path, subcommand: &str, args: &[OsString]) -> Result<Command> {
    let mut command = Command::new(path);
    command.env_remove("RECALL_SERVICE_VERSION").env_remove("RECALL_SERVICE_DIR");
    command.arg(subcommand).args(args);
    command.env("RECALL_BIN", std::env::current_exe()?);
    Ok(command)
}

fn run_capability_subcommand_with_root(
    capability: Capability,
    subcommand: &str,
    args: &[OsString],
    root: &Path,
) -> Result<Option<ExitStatus>> {
    let Some(path) = resolve_capability_binary(capability, root)? else {
        return Ok(None);
    };
    let mut command = build_managed_command(&path, subcommand, args)?;
    let status = command.status().with_context(|| format!("failed to run {}", path.display()))?;
    Ok(Some(status))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extension::installed_path;
    #[cfg(unix)]
    use crate::extension::{
        InstalledExtension, InstalledState, managed_binary_path, package_binary_path,
        run_remove_with_root, save_installed_state,
    };
    #[cfg(unix)]
    use std::collections::BTreeMap;
    use std::fs;

    #[cfg(unix)]
    fn write_executable(path: &Path, body: &str) {
        use std::os::unix::fs::PermissionsExt;

        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn missing_extension_and_unregistered_bin_return_none_and_corrupt_state_fails_closed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(
            run_capability_subcommand_with_root(Capability::SessionTrash, "delete", &[], root)
                .unwrap()
                .is_none()
        );

        #[cfg(unix)]
        {
            write_executable(&managed_binary_path(root, "delete"), "#!/bin/sh\nexit 0\n");
            assert!(
                run_capability_subcommand_with_root(Capability::SessionTrash, "delete", &[], root)
                    .unwrap()
                    .is_none()
            );
        }

        fs::create_dir_all(root).unwrap();
        fs::write(installed_path(root), "{not valid json").unwrap();
        assert!(
            run_capability_subcommand_with_root(Capability::SessionTrash, "delete", &[], root)
                .is_err()
        );

        fs::write(
            installed_path(root),
            r#"{"schema":1,"extensions":{"alt":{"version":"../../outside","description":"","capabilities":{"session_trash":1}}}}"#,
        )
        .unwrap();
        assert!(resolve_capability_binary(Capability::SessionTrash, root).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn resolves_non_delete_capability_provider_rejects_mismatches_and_handles_ambiguity() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let output = root.join("alt.txt");
        let alt_bin = package_binary_path(root, "alttrash", "0.1.0");
        write_executable(&alt_bin, "#!/bin/sh\nprintf \"%s|%s\" \"$1\" \"$2\" > \"$3\"\n");

        let mut extensions = BTreeMap::new();
        extensions.insert(
            "alttrash".to_string(),
            InstalledExtension {
                version: "0.1.0".to_string(),
                description: "Alternative trash".to_string(),
                capabilities: BTreeMap::from([("session_trash".to_string(), 1)]),
            },
        );
        save_installed_state(root, &InstalledState { schema: 1, extensions }).unwrap();

        let status = run_capability_subcommand_with_root(
            Capability::SessionTrash,
            "delete",
            &[OsString::from("--id"), output.as_os_str().to_os_string()],
            root,
        )
        .unwrap()
        .expect("alttrash provider runs");
        assert!(status.success());
        assert_eq!(fs::read_to_string(&output).unwrap(), "delete|--id");

        let mut incompatible_delete = BTreeMap::new();
        incompatible_delete.insert(
            "delete".to_string(),
            InstalledExtension {
                version: "0.2.0".to_string(),
                description: String::new(),
                capabilities: BTreeMap::from([("other_cap".to_string(), 1)]),
            },
        );
        write_executable(&package_binary_path(root, "delete", "0.2.0"), "#!/bin/sh\nexit 0\n");
        save_installed_state(root, &InstalledState { schema: 1, extensions: incompatible_delete })
            .unwrap();
        assert!(resolve_capability_binary(Capability::SessionTrash, root).unwrap().is_none());

        let mut ambiguous = BTreeMap::new();
        ambiguous.insert(
            "alttrash".to_string(),
            InstalledExtension {
                version: "0.1.0".to_string(),
                description: String::new(),
                capabilities: BTreeMap::from([("session_trash".to_string(), 1)]),
            },
        );
        ambiguous.insert(
            "delete".to_string(),
            InstalledExtension {
                version: "0.1.0".to_string(),
                description: String::new(),
                capabilities: BTreeMap::new(),
            },
        );
        save_installed_state(root, &InstalledState { schema: 1, extensions: ambiguous }).unwrap();
        assert_eq!(
            resolve_capability_binary(Capability::SessionTrash, root).unwrap(),
            Some(alt_bin)
        );

        write_executable(&package_binary_path(root, "delete", "0.1.0"), "#!/bin/sh\nexit 0\n");
        let err = resolve_capability_binary(Capability::SessionTrash, root).unwrap_err();
        let message = err.to_string();
        assert!(message.contains("alttrash") && message.contains("delete"), "err: {message}");
    }

    #[cfg(unix)]
    fn run_installed_probe(root: &Path) {
        let output = root.join("captured.txt");
        let pkg_bin = installed_binary_path(root, "delete", "0.1.0");
        let bin_mirror = managed_binary_path(root, "delete");
        let script = r#"#!/bin/sh
printf "%s|%s|%s" "$RECALL_BIN" "$1" "$2" > "$3"
if [ "$2" = "fail-42" ]; then
  exit 42
fi
"#;
        write_executable(&pkg_bin, script);
        write_executable(&bin_mirror, script);

        let mut extensions = BTreeMap::new();
        extensions.insert(
            "delete".to_string(),
            InstalledExtension {
                version: "0.1.0".to_string(),
                description: "Delete extension".to_string(),
                capabilities: BTreeMap::new(),
            },
        );
        save_installed_state(root, &InstalledState { schema: 1, extensions }).unwrap();

        let status = run_capability_subcommand_with_root(
            Capability::SessionTrash,
            "delete",
            &[OsString::from("--id"), output.as_os_str().to_os_string()],
            root,
        )
        .unwrap()
        .expect("installed extension runs");
        let fail_status = run_capability_subcommand_with_root(
            Capability::SessionTrash,
            "trash",
            &[OsString::from("fail-42"), output.as_os_str().to_os_string()],
            root,
        )
        .unwrap()
        .expect("installed extension runs");

        assert!(status.success());
        assert_eq!(fail_status.code(), Some(42));
        let recorded = fs::read_to_string(&output).unwrap();
        let current_exe = std::env::current_exe().unwrap();
        assert_eq!(recorded, format!("{}|trash|fail-42", current_exe.display()));

        run_remove_with_root("delete", root).unwrap();
        write_executable(&bin_mirror, "#!/bin/sh\nexit 0\n");
        let after_remove =
            run_capability_subcommand_with_root(Capability::SessionTrash, "delete", &[], root)
                .unwrap();
        assert!(after_remove.is_none());
    }

    #[cfg(unix)]
    #[test]
    fn managed_subcommand_overrides_inherited_recall_bin_without_unsafe() {
        let test_bin = std::env::current_exe().unwrap();
        if std::env::var_os("RECALL_MANAGED_BRIDGE_CHILD").is_some() {
            assert_eq!(std::env::var_os("RECALL_BIN"), Some(OsString::from("/nonexistent/recall")));
            let dir = tempfile::tempdir().unwrap();
            run_installed_probe(dir.path());
            return;
        }
        let status = Command::new(&test_bin)
            .env("RECALL_MANAGED_BRIDGE_CHILD", "1")
            .env("RECALL_BIN", "/nonexistent/recall")
            .args([
                "--exact",
                "extension::managed::tests::managed_subcommand_overrides_inherited_recall_bin_without_unsafe",
                "--nocapture",
            ])
            .status()
            .unwrap();
        assert!(status.success());
    }

    #[test]
    fn has_capability_and_run_session_trash_fail_closed_when_missing() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(!has_capability_with_root(Capability::SessionTrash, root).unwrap());
        let err = run_session_trash_with_root(&["s-1".to_string()], root).unwrap_err();
        assert!(err.to_string().contains("session_trash"), "err: {err}");
    }

    #[cfg(unix)]
    #[test]
    fn has_capability_and_run_session_trash_capture_stdio_and_surface_trimmed_stderr() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let args_file = root.join("args.txt");
        let provider_bin = package_binary_path(root, "alttrash", "0.1.0");
        let script = format!(
            "#!/bin/sh\nprintf '%s' \"$*\" > '{}'\nfor arg in \"$@\"; do\n  if [ \"$arg\" = \"fail-id\" ]; then\n    printf '  cannot trash locked session  \\n' >&2\n    exit 7\n  fi\ndone\nprintf 'noisy stdout ignored\\n'\n",
            args_file.display()
        );
        write_executable(&provider_bin, &script);

        let mut extensions = BTreeMap::new();
        extensions.insert(
            "alttrash".to_string(),
            InstalledExtension {
                version: "0.1.0".to_string(),
                description: "Trash provider".to_string(),
                capabilities: BTreeMap::from([("session_trash".to_string(), 1)]),
            },
        );
        save_installed_state(root, &InstalledState { schema: 1, extensions }).unwrap();

        assert!(has_capability_with_root(Capability::SessionTrash, root).unwrap());
        run_session_trash_with_root(&["s-1".to_string(), "s-2".to_string()], root).unwrap();
        let recorded_args = fs::read_to_string(&args_file).unwrap();
        assert_eq!(recorded_args, "delete --id s-1 --id s-2");
        assert!(!recorded_args.contains("--yes"));

        let err = run_session_trash_with_root(&["s-1".to_string(), "fail-id".to_string()], root)
            .unwrap_err();
        assert_eq!(err.to_string(), "cannot trash locked session");
    }
}
