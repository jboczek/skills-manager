use anyhow::{Context, Result};
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::cli::{ConfigArgs, ConfigSubcommand};
use crate::config::{Config, WriteOutcome};

pub fn run(args: ConfigArgs) -> Result<()> {
    let path = args
        .config
        .or_else(Config::default_path)
        .context("cannot determine config file path")?;

    match args.subcommand {
        ConfigSubcommand::Init { force } => match Config::write_starter(&path, force)? {
            WriteOutcome::Created => println!("Created config: {}", path.display()),
            WriteOutcome::AlreadyExists => {
                println!("Config already exists: {}", path.display())
            }
            WriteOutcome::Replaced => println!("Reset config: {}", path.display()),
        },
        ConfigSubcommand::Path => println!("{}", path.display()),
        ConfigSubcommand::Edit => {
            let visual = std::env::var_os("VISUAL");
            let editor = std::env::var_os("EDITOR");
            edit_config_with(
                &path,
                open_associated,
                launch_editor,
                visual.as_deref(),
                editor.as_deref(),
            )?;
        }
        ConfigSubcommand::Show {
            effective,
            defaults,
            ..
        } => {
            if defaults {
                print!("{}", Config::default_config().to_toml()?);
                return Ok(());
            }
            if !effective {
                if !path.exists() {
                    println!(
                        "No config found at {}.\nRun `skills-manager config init` to create one.",
                        path.display()
                    );
                    return Ok(());
                }
                let contents = fs::read_to_string(&path)
                    .with_context(|| format!("failed to read config file: {}", path.display()))?;
                print!("{contents}");
                return Ok(());
            }
            let config = if path.exists() {
                Config::load_from(&path)?
            } else {
                Config::default_config()
            };
            let context = config.resolve_global_context()?;
            for diagnostic in context.diagnostics {
                eprintln!("WARN: {diagnostic}");
            }
            print!("{}", config.to_toml()?);
        }
    }
    Ok(())
}

fn edit_config_with(
    path: &Path,
    open_associated: impl FnOnce(&Path) -> Result<(), String>,
    mut launch_editor: impl FnMut(&str, &[String], &Path) -> Result<(), String>,
    visual: Option<&OsStr>,
    editor: Option<&OsStr>,
) -> Result<()> {
    let path = std::path::absolute(path).context("cannot resolve config path")?;
    if path.is_dir() {
        anyhow::bail!("config path is a directory: {}", path.display());
    }
    if !path.exists() {
        anyhow::bail!(
            "no config found at {}. Run `skills-manager config init` to create one before editing.",
            path.display()
        );
    }

    let mut failures = Vec::new();
    if let Err(error) = open_associated(&path) {
        failures.push(format!("OS file association failed: {error}"));
    } else {
        return Ok(());
    }

    for (name, value) in [("VISUAL", visual), ("EDITOR", editor)] {
        let Some(value) = value else { continue };
        let command = match parse_editor_command(value) {
            Ok(Some(command)) => command,
            Ok(None) => continue,
            Err(error) => {
                failures.push(format!("{name} could not be parsed: {error}"));
                continue;
            }
        };
        match launch_editor(&command.0, &command.1, &path) {
            Ok(()) => return Ok(()),
            Err(error) => failures.push(format!("{name} editor failed: {error}")),
        }
    }

    anyhow::bail!(
        "could not open config file {}. {}. Set VISUAL or EDITOR to an editor command and try again.",
        path.display(),
        failures.join("; ")
    )
}

fn open_associated(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    let result = open::that_detached(path);
    #[cfg(not(windows))]
    let result = open::that(path);
    result.map_err(|error| error.to_string())
}

fn parse_editor_command(value: &OsStr) -> Result<Option<(String, Vec<String>)>, String> {
    let value = value
        .to_str()
        .ok_or_else(|| "command is not valid UTF-8".to_string())?;
    if value.trim().is_empty() {
        return Ok(None);
    }

    #[cfg(windows)]
    let mut arguments = windows_args::Args::parse_cmd(value);
    #[cfg(not(windows))]
    let mut arguments = shell_words::split(value)
        .map_err(|error| error.to_string())?
        .into_iter();

    let Some(program) = arguments.next() else {
        return Ok(None);
    };
    if program.is_empty() {
        return Err("command has an empty executable".to_string());
    }
    Ok(Some((program, arguments.collect())))
}

fn launch_editor(program: &str, arguments: &[String], path: &Path) -> Result<(), String> {
    let status = Command::new(program)
        .args(arguments)
        .arg(path)
        .status()
        .map_err(|error| format!("could not launch {program:?}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program:?} exited with {status}"))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::ffi::OsStr;
    use std::fs;
    use std::path::{Path, PathBuf};

    use tempfile::TempDir;

    use super::edit_config_with;

    fn config_path(temp: &TempDir) -> PathBuf {
        let name = if cfg!(windows) {
            "config with spaces & (special).toml"
        } else {
            "config with spaces, \"quoted\" & $(literal);.toml"
        };
        let path = temp.path().join(name);
        fs::write(&path, "invalid TOML [[[\n").unwrap();
        path
    }

    #[test]
    fn associated_application_has_priority_over_configured_editors() {
        let temp = TempDir::new().unwrap();
        let path = config_path(&temp);
        let calls = RefCell::new(Vec::new());

        let result = edit_config_with(
            &path,
            |opened| {
                calls
                    .borrow_mut()
                    .push(("association", opened.to_path_buf()));
                Ok(())
            },
            |program, _, _| {
                calls.borrow_mut().push(("editor", PathBuf::from(program)));
                Ok(())
            },
            Some(OsStr::new("visual --wait")),
            Some(OsStr::new("editor --wait")),
        );

        assert!(result.is_ok());
        assert_eq!(calls.into_inner(), [("association", path)]);
    }

    #[test]
    fn failed_association_tries_visual_then_editor_with_parsed_args_and_opaque_path() {
        let temp = TempDir::new().unwrap();
        let path = config_path(&temp);
        let visual = if cfg!(windows) {
            r#""C:\Program Files\Visual Editor\editor.exe" --wait --title="config edit""#
        } else {
            r#""/Program Files/Visual Editor/editor" --wait --title="config edit""#
        };
        let calls = RefCell::new(Vec::new());

        let result = edit_config_with(
            &path,
            |_| Err("no associated application".to_string()),
            |program, args, opened| {
                calls
                    .borrow_mut()
                    .push((program.to_string(), args.to_vec(), opened.to_path_buf()));
                if program.contains("Visual") {
                    Err("visual failed".to_string())
                } else {
                    Ok(())
                }
            },
            Some(OsStr::new(visual)),
            Some(OsStr::new("fallback-editor --wait")),
        );

        assert!(result.is_ok());
        let calls = calls.into_inner();
        let expected_visual = if cfg!(windows) {
            r"C:\Program Files\Visual Editor\editor.exe"
        } else {
            "/Program Files/Visual Editor/editor"
        };
        assert_eq!(calls[0].0, expected_visual);
        assert_eq!(calls[0].1, ["--wait", "--title=config edit"]);
        assert_eq!(calls[0].2, path);
        assert_eq!(calls[1].0, "fallback-editor");
        assert_eq!(calls[1].1, ["--wait"]);
        assert_eq!(calls[1].2, path);
    }

    #[test]
    fn whitespace_editor_variables_are_ignored() {
        let temp = TempDir::new().unwrap();
        let path = config_path(&temp);
        let calls = RefCell::new(Vec::new());

        for visual in ["", " \t "] {
            let result = edit_config_with(
                &path,
                |_| Err("association failed".to_string()),
                |program, _, _| {
                    calls.borrow_mut().push(program.to_string());
                    Ok(())
                },
                Some(OsStr::new(visual)),
                Some(OsStr::new("fallback-editor")),
            );

            assert!(result.is_ok());
        }
        assert_eq!(calls.into_inner(), ["fallback-editor", "fallback-editor"]);
    }

    #[test]
    fn blank_visual_and_editor_values_do_not_launch() {
        let temp = TempDir::new().unwrap();
        let path = config_path(&temp);
        let launches = Cell::new(0);

        let error = edit_config_with(
            &path,
            |_| Err("association failed".to_string()),
            |_, _, _| {
                launches.set(launches.get() + 1);
                Ok(())
            },
            Some(OsStr::new(" \t ")),
            Some(OsStr::new("")),
        )
        .unwrap_err()
        .to_string();

        assert_eq!(launches.get(), 0);
        assert!(error.contains("association failed"));
        assert!(error.contains("Set VISUAL or EDITOR"));
    }

    #[test]
    fn invalid_saved_toml_is_opened_without_rewriting_it() {
        let temp = TempDir::new().unwrap();
        let path = config_path(&temp);
        let original = fs::read(&path).unwrap();

        let result = edit_config_with(
            &path,
            |_| Err("association failed".to_string()),
            |_, _, _| Ok(()),
            None,
            Some(OsStr::new("editor")),
        );

        assert!(result.is_ok());
        assert_eq!(fs::read(path).unwrap(), original);
    }

    #[test]
    fn missing_and_directory_targets_fail_without_launching_or_writing() {
        let temp = TempDir::new().unwrap();
        let missing = temp.path().join("missing config.toml");
        let directory = temp.path().join("config directory");
        fs::create_dir(&directory).unwrap();
        let launches = Cell::new(0);

        for path in [&missing, &directory] {
            let result = edit_config_with(
                path,
                |_| {
                    launches.set(launches.get() + 1);
                    Ok(())
                },
                |_, _, _| {
                    launches.set(launches.get() + 1);
                    Ok(())
                },
                Some(OsStr::new("editor")),
                Some(OsStr::new("editor")),
            );
            assert!(result.is_err());
        }

        assert_eq!(launches.into_inner(), 0);
        assert!(!missing.exists());
        assert!(directory.is_dir());
        let missing_error = edit_config_with(&missing, |_| Ok(()), |_, _, _| Ok(()), None, None)
            .unwrap_err()
            .to_string();
        assert!(missing_error.contains("config init"));
    }

    #[cfg(unix)]
    #[test]
    fn relative_dash_prefixed_symlink_is_made_absolute_without_resolving_it() {
        use std::os::unix::fs::symlink;

        struct RemoveLink(PathBuf);
        impl Drop for RemoveLink {
            fn drop(&mut self) {
                let _ = fs::remove_file(&self.0);
            }
        }

        let temp = TempDir::new().unwrap();
        let target = config_path(&temp);
        let filename = format!(
            "-config-edit-{}.toml",
            temp.path().file_name().unwrap().to_string_lossy()
        );
        let relative = PathBuf::from(filename);
        let cwd = std::env::current_dir().unwrap();
        let link = cwd.join(&relative);
        symlink(&target, &link).unwrap();
        let _cleanup = RemoveLink(link.clone());
        let opened_path = RefCell::new(None);

        let result = edit_config_with(
            &relative,
            |opened| {
                *opened_path.borrow_mut() = Some(opened.to_path_buf());
                Ok(())
            },
            |_, _, _| panic!("associated open succeeded"),
            None,
            None,
        );

        assert!(result.is_ok());
        let opened_path = opened_path.into_inner().unwrap();
        assert_eq!(opened_path, cwd.join(&relative));
        assert!(opened_path.is_absolute());
        assert!(opened_path.is_symlink());
        assert_eq!(
            opened_path.extension().and_then(OsStr::to_str),
            Some("toml")
        );
    }

    #[test]
    fn reports_association_and_both_editor_failures() {
        let temp = TempDir::new().unwrap();
        let path = config_path(&temp);
        let error = edit_config_with(
            &path,
            |_| Err("association unavailable".to_string()),
            |program, _, _: &Path| Err(format!("{program} exited unsuccessfully")),
            Some(OsStr::new("visual")),
            Some(OsStr::new("editor")),
        )
        .unwrap_err()
        .to_string();

        for detail in [
            "association unavailable",
            "visual exited",
            "editor exited",
            "VISUAL",
            "EDITOR",
        ] {
            assert!(error.contains(detail), "missing {detail:?} in {error}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn windows_editor_parsing_preserves_unquoted_backslashes() {
        let command = super::parse_editor_command(OsStr::new(r"C:\Tools\Code.exe --wait"))
            .unwrap()
            .unwrap();

        assert_eq!(command.0, r"C:\Tools\Code.exe");
        assert_eq!(command.1, ["--wait"]);
    }

    #[cfg(unix)]
    #[test]
    fn real_editor_launcher_passes_argv_and_reports_nonzero_status() {
        use std::os::unix::fs::PermissionsExt;

        let temp = TempDir::new().unwrap();
        let path = config_path(&temp);
        let executable = temp.path().join("fake editor");
        fs::write(
            &executable,
            "#!/bin/sh\nprintf '%s\\0' \"$@\" > \"$(dirname \"$0\")/recorded-args\"\nexit 37\n",
        )
        .unwrap();
        let mut permissions = fs::metadata(&executable).unwrap().permissions();
        permissions.set_mode(0o700);
        fs::set_permissions(&executable, permissions).unwrap();
        let visual = format!(
            "\"{}\" --wait --label \"value with spaces\"",
            executable.display()
        );

        let error = edit_config_with(
            &path,
            |_| Err("controlled association failure".to_string()),
            super::launch_editor,
            Some(OsStr::new(&visual)),
            None,
        )
        .unwrap_err()
        .to_string();

        assert!(error.contains("VISUAL editor failed"), "{error}");
        assert!(error.contains("exit status: 37"), "{error}");
        let recorded = fs::read(temp.path().join("recorded-args")).unwrap();
        let expected = format!(
            "--wait\0--label\0value with spaces\0{}\0",
            path.to_str().unwrap()
        );
        assert_eq!(recorded, expected.as_bytes());
    }
}
