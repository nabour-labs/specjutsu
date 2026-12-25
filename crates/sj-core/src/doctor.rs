//! `sj doctor`: check the project file, packages, runner executables, placeholder junit
//! suites and spec folders.
//!
//! Probes never install, sync or build anything.

use std::path::{Path, PathBuf};

use crate::adopt::{PLACEHOLDER_COMMAND, PLACEHOLDER_REPORT};
use crate::config::{self, Config, Package, Runner};

/// One line per problem; empty when the setup is sound.
pub fn check(root: &Path) -> Vec<String> {
    let config = match config::load(root) {
        Ok(c) => c,
        Err(e) => return vec![one_line(&format!("{e:#}"))],
    };
    let mut out = Vec::new();
    if let Err(e) = config.check_spec_root(root, Path::new(&config.spec_root)) {
        out.push(format!("{e:#}"));
    }
    for p in &config.packages {
        if p.suites.is_empty() {
            out.push(format!("no runner: {}", p.path));
        }
    }
    let mut seen = Vec::new();
    for p in &config.packages {
        for s in &p.suites {
            if seen.contains(&(s.runner, &p.path)) {
                continue;
            }
            seen.push((s.runner, &p.path));
            if !runner_available(root, p, s.runner) {
                out.push(format!("missing runner {} ({})", s.runner.as_str(), p.path));
            }
        }
    }
    for p in &config.packages {
        let placeholder = p.suites.iter().any(|s| {
            s.runner == Runner::Junit
                && (s.command.as_deref() == Some(PLACEHOLDER_COMMAND)
                    || s.report.as_deref() == Some(PLACEHOLDER_REPORT))
        });
        if placeholder {
            out.push(format!(
                "placeholder junit suite: {} (set command and report)",
                p.path
            ));
        }
    }
    out.extend(missing_spec_dirs(root, &config));
    out
}

/// The setup commands to run on a checkout without its dependencies, each with the number of
/// suites waiting on it, in config order. Empty when the config doesn't load.
pub fn setup_hints(root: &Path) -> Vec<(String, usize)> {
    let Ok(config) = config::load(root) else {
        return Vec::new();
    };
    let mut out: Vec<(String, usize)> = Vec::new();
    for p in &config.packages {
        for s in &p.suites {
            let folder = match s.runner {
                Runner::Vitest | Runner::Jest | Runner::Playwright => "node_modules".into(),
                Runner::Pytest => uv_environment(),
                Runner::Cargo | Runner::Junit => continue,
            };
            let setup = s.setup.as_deref().map_or("", str::trim);
            if setup.is_empty()
                || up_to_root(root, &package_dir(root, p)).any(|d| d.join(&folder).is_dir())
                || runner_available(root, p, s.runner)
            {
                continue;
            }
            match out.iter_mut().find(|(command, _)| command == setup) {
                Some((_, suites)) => *suites += 1,
                None => out.push((setup.to_owned(), 1)),
            }
        }
    }
    out
}

/// Drop the source excerpt (`  |` gutter lines) from a TOML error and join what is left.
fn one_line(msg: &str) -> String {
    msg.lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty() && !l.trim_start().starts_with('|') && !l.contains(" | "))
        .collect::<Vec<_>>()
        .join(": ")
}

fn missing_spec_dirs(root: &Path, config: &Config) -> Vec<String> {
    ["specs", "changes"]
        .iter()
        .map(|d| format!("{}/{d}", config.spec_root))
        .filter(|rel| !root.join(rel).is_dir())
        .map(|rel| format!("missing spec root: {rel}"))
        .collect()
}

fn package_dir(root: &Path, pkg: &Package) -> PathBuf {
    if pkg.path == "." {
        root.to_path_buf()
    } else {
        root.join(&pkg.path)
    }
}

/// `dir` and its parents up to and including `root`.
fn up_to_root<'a>(root: &'a Path, dir: &'a Path) -> impl Iterator<Item = &'a Path> {
    std::iter::successors(
        Some(dir),
        move |&d| if d == root { None } else { d.parent() },
    )
}

fn runner_available(root: &Path, pkg: &Package, runner: Runner) -> bool {
    let dir = package_dir(root, pkg);
    match runner {
        Runner::Cargo => on_path("cargo").is_some(),
        // An arbitrary shell command: nothing to probe.
        Runner::Junit => true,
        Runner::Vitest | Runner::Jest | Runner::Playwright => {
            let bin = match runner {
                Runner::Vitest => "vitest",
                Runner::Jest => "jest",
                _ => "playwright",
            };
            node_bin(root, &dir, bin)
        }
        Runner::Pytest => {
            on_path("pytest").is_some() || (on_path("uv").is_some() && venv_pytest(&dir))
        }
    }
}

/// The environment `uv` uses for a project: a folder name, or an absolute path.
fn uv_environment() -> PathBuf {
    std::env::var_os("UV_PROJECT_ENVIRONMENT")
        .filter(|v| !v.is_empty())
        .map_or_else(|| ".venv".into(), PathBuf::from)
}

/// `pytest` in the environment of `dir` or of any parent. The walk goes past the project root,
/// which can be a subfolder of a uv workspace.
fn venv_pytest(dir: &Path) -> bool {
    let env = uv_environment();
    let bin = if cfg!(windows) { "Scripts" } else { "bin" };
    // A relative `.` has no parents.
    std::path::absolute(dir).is_ok_and(|dir| {
        dir.ancestors()
            .any(|d| executable_in(&d.join(&env).join(bin), "pytest").is_some())
    })
}

/// `node_modules/.bin/<name>` in `dir` or any parent up to and including `root`.
fn node_bin(root: &Path, dir: &Path, name: &str) -> bool {
    up_to_root(root, dir)
        .any(|d| executable_in(&d.join("node_modules").join(".bin"), name).is_some())
}

/// The first `name` on `PATH`, honouring `PATHEXT` on Windows.
pub fn on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).find_map(|d| executable_in(&d, name))
}

fn executable_in(dir: &Path, name: &str) -> Option<PathBuf> {
    if cfg!(windows) {
        let exts = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into());
        std::iter::once(String::new())
            .chain(exts.split(';').filter(|e| !e.is_empty()).map(str::to_owned))
            .map(|ext| dir.join(format!("{name}{ext}")))
            .find(|p| p.is_file())
    } else {
        let p = dir.join(name);
        is_executable(&p).then_some(p)
    }
}

#[cfg(unix)]
fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(p: &Path) -> bool {
    p.is_file()
}
