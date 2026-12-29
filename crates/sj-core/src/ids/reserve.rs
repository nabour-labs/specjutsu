//! `sj ids reserve`: scenario numbers held for a change in `.specjutsu/ids.json` of the main
//! worktree, under a lock so concurrent runs never hand out the same number.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

/// One held range of a prefix's numbers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reservation {
    pub change: String,
    pub prefix: String,
    pub from: u64,
    pub to: u64,
    /// When it was made, RFC 3339 UTC.
    pub at: String,
}

/// The contents of `ids.json`.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Reservations {
    pub v: u32,
    pub reservations: Vec<Reservation>,
}

const LOCK_WAIT: Duration = Duration::from_secs(5);
const LOCK_STALE: Duration = Duration::from_secs(60);

/// Give `change` `n` (1..=100) numbers of `prefix` that no scenario uses, and return them as
/// runs of consecutive numbers, `(first, last)`. The lowest ones `change` already holds come
/// first; only the shortfall is newly reserved, above every number used under `spec_root` or
/// another worktree's spec root, named by an open change's task line, or held by any reservation
/// (IDS-049..052, IDS-071, IDS-075..078).
pub fn reserve(
    project_root: &Path,
    spec_root: &Path,
    change: &str,
    prefix: &str,
    n: u64,
) -> Result<Vec<(u64, u64)>> {
    if !(1..=100).contains(&n) {
        bail!("n must be between 1 and 100, got {n}");
    }
    if !super::is_prefix(prefix) {
        bail!("`{prefix}` is not an ID prefix: a capital letter, then capitals or digits");
    }
    let (used, highest) = super::used_and_highest(project_root, spec_root)?;
    let used: BTreeSet<u64> = used
        .iter()
        .filter_map(|id| id.strip_prefix(prefix)?.strip_prefix('-')?.parse().ok())
        .collect();
    let dir = crate::local::dir(project_root)?;
    let lock = Lock::take(&dir)?;
    let path = dir.join("ids.json");
    let mut all = read(&path)?;
    // Read under the lock, so two runs for one change can't both top up.
    let mut numbers: BTreeSet<u64> = all
        .reservations
        .iter()
        .filter(|r| r.change == change && r.prefix == prefix)
        .flat_map(|r| r.from..=r.to)
        .filter(|k| !used.contains(k))
        .collect();
    numbers = numbers.into_iter().take(n as usize).collect();
    let short = n - numbers.len() as u64;
    if short > 0 {
        let top = all
            .reservations
            .iter()
            .filter(|r| r.prefix == prefix)
            .map(|r| r.to)
            .max()
            .unwrap_or(0);
        let from = highest.get(prefix).copied().unwrap_or(0).max(top) + 1;
        let to = from + short - 1;
        all.v = 1;
        all.reservations.push(Reservation {
            change: change.to_string(),
            prefix: prefix.to_string(),
            from,
            to,
            at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        });
        lock.check()?;
        write(&dir, &path, &all)?;
        numbers.extend(from..=to);
    }
    let mut runs: Vec<(u64, u64)> = Vec::new();
    for k in numbers {
        match runs.last_mut() {
            Some((_, last)) if *last + 1 == k => *last = k,
            _ => runs.push((k, k)),
        }
    }
    Ok(runs)
}

/// Drop every reservation `change` holds and return how many numbers they held (IDS-035).
pub fn release(project_root: &Path, change: &str) -> Result<u64> {
    let dir = crate::local::dir(project_root)?;
    release_in(&dir, change)
}

/// Release `change`'s reservations after it is archived (IDS-036). Outside a git repository,
/// or with no `ids.json`, there is nothing to release and nothing is written.
pub fn release_archived(project_root: &Path, change: &str) -> Result<u64> {
    let Ok(dir) = crate::local::path(project_root) else {
        return Ok(0);
    };
    if !dir.join("ids.json").exists() {
        return Ok(0);
    }
    release_in(&dir, change)
}

/// Every reservation in the main worktree's `ids.json`, read without creating `.specjutsu/`;
/// none outside a git repository or with no `ids.json` (IDS-034).
pub fn held(project_root: &Path) -> Result<Vec<Reservation>> {
    let Ok(dir) = crate::local::path(project_root) else {
        return Ok(Vec::new());
    };
    Ok(read(&dir.join("ids.json"))?.reservations)
}

fn release_in(dir: &Path, change: &str) -> Result<u64> {
    let lock = Lock::take(dir)?;
    let path = dir.join("ids.json");
    let mut all = read(&path)?;
    let (gone, kept): (Vec<_>, Vec<_>) = all
        .reservations
        .into_iter()
        .partition(|r| r.change == change);
    all.reservations = kept;
    let n = gone.iter().map(|r| r.to - r.from + 1).sum();
    if !gone.is_empty() {
        all.v = 1;
        lock.check()?;
        write(dir, &path, &all)?;
    }
    Ok(n)
}

fn read(path: &Path) -> Result<Reservations> {
    match std::fs::read_to_string(path) {
        Ok(text) => {
            serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Reservations {
            v: 1,
            reservations: Vec::new(),
        }),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// Write `all` to `path` through a temporary file in `dir` and a rename.
fn write(dir: &Path, path: &Path, all: &Reservations) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(serde_json::to_string_pretty(all)?.as_bytes())?;
    tmp.write_all(b"\n")?;
    tmp.persist(path)
        .with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

/// `ids.lock`, created exclusively and removed on drop. It holds a token unique to its run.
struct Lock {
    path: PathBuf,
    token: String,
}

impl Lock {
    fn take(dir: &Path) -> Result<Lock> {
        let path = dir.join("ids.lock");
        let start = Instant::now();
        loop {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(mut f) => {
                    let nanos = SystemTime::now()
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .map_or(0, |d| d.as_nanos());
                    let token = format!("{}-{nanos}", std::process::id());
                    if let Err(e) = f.write_all(token.as_bytes()) {
                        let _ = std::fs::remove_file(&path);
                        return Err(e).with_context(|| format!("writing {}", path.display()));
                    }
                    return Ok(Lock { path, token });
                }
                // On Windows a lock just removed while another run had it open stays
                // delete-pending for a moment, and creating it fails with PermissionDenied.
                // Elsewhere PermissionDenied means a folder this run cannot write to.
                Err(e)
                    if e.kind() == std::io::ErrorKind::AlreadyExists
                        || (cfg!(windows) && e.kind() == std::io::ErrorKind::PermissionDenied) =>
                {
                    if e.kind() == std::io::ErrorKind::PermissionDenied {
                        if start.elapsed() >= LOCK_WAIT {
                            return Err(e).with_context(|| format!("creating {}", path.display()));
                        }
                    } else if let Some(id) = stale_id(&path) {
                        take_over(dir, &path, &id);
                        continue;
                    }
                    if start.elapsed() >= LOCK_WAIT {
                        bail!(
                            "{} is held by another sj run; try again, or remove it if no sj \
                             is running",
                            path.display()
                        );
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(e) => return Err(e).with_context(|| format!("creating {}", path.display())),
            }
        }
    }

    /// Whether `ids.lock` still holds this run's token.
    fn ours(&self) -> bool {
        std::fs::read_to_string(&self.path).is_ok_and(|t| t == self.token)
    }

    /// Fail if another run took this lock over as stale while it was held.
    fn check(&self) -> Result<()> {
        if !self.ours() {
            bail!(
                "{} was taken over by another sj run; nothing was changed, try again",
                self.path.display()
            );
        }
        Ok(())
    }
}

/// The identity of the lock at `path` (its token and modified time) if it is stale. Both are
/// read through one handle, so they belong to the same file.
fn stale_id(path: &Path) -> Option<String> {
    let mut f = std::fs::File::open(path).ok()?;
    let modified = f.metadata().and_then(|m| m.modified()).ok()?;
    let age = SystemTime::now().duration_since(modified).ok()?;
    if age <= LOCK_STALE {
        return None;
    }
    let mut text = String::new();
    let _ = std::io::Read::read_to_string(&mut f, &mut text);
    let token: String = text
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    let since = modified
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    Some(format!("{token}-{since}"))
}

/// Remove the stale lock `id` at `path`, if this run is the one to take it over: the first to
/// create `ids.lock.stale-<id>`. That marker is never removed, so no later run can mistake the
/// next holder's lock for this stale one and remove it too.
fn take_over(dir: &Path, path: &Path, id: &str) {
    let marker = dir.join(format!("ids.lock.stale-{id}"));
    if std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(marker)
        .is_ok()
    {
        let _ = std::fs::remove_file(path);
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        // Remove only our own lock, never the next holder's after a stale takeover.
        if self.ours() {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Write `ids.lock` in `dir` holding `token`, last modified 10 minutes ago.
    fn stale_lock(dir: &Path, token: &str) -> PathBuf {
        let path = dir.join("ids.lock");
        std::fs::write(&path, token).unwrap();
        std::fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(SystemTime::now() - Duration::from_secs(600))
            .unwrap();
        path
    }

    // spec: IDS-052
    #[test]
    fn ids_052_a_late_stale_takeover_leaves_the_next_holders_lock() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let path = stale_lock(dir, "4242-1");
        let id = stale_id(&path).expect("a 10-minute-old lock is stale");

        // One run takes the stale lock over and the next run takes the lock.
        take_over(dir, &path, &id);
        let next = Lock::take(dir).unwrap();

        // A second run that saw the same stale lock now tries to take it over too.
        take_over(dir, &path, &id);

        assert!(path.exists(), "the next holder's ids.lock was removed");
        assert!(
            next.ours(),
            "ids.lock no longer holds the next holder's token"
        );
    }

    // spec: IDS-052
    #[test]
    fn ids_052_a_taken_over_lock_leaves_the_new_holders_lock_on_drop() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let lock = Lock::take(dir).unwrap();
        let path = dir.join("ids.lock");

        // Another run took our lock over as stale and now holds it.
        std::fs::write(&path, "4242-2").unwrap();
        drop(lock);

        assert!(
            path.exists(),
            "dropping our lock removed the new holder's ids.lock"
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "4242-2");
    }
}
