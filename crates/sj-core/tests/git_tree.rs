//! `Git::tree`: a commit's files listed once and read through one git process.

mod support;

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use sj_core::git::Git;
use support::Repo;

fn empty_repo() -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.git(&["config", "core.autocrlf", "false"]);
    // The corrupt and missing objects need the loose files to stay where they are.
    repo.git(&["config", "gc.auto", "0"]);
    repo
}

/// `len` bytes of pseudo-random hex in lines of 63 digits, different for each `seed` above 0:
/// text that zlib can't shrink to much less than half.
fn hex_lines(len: usize, mut seed: u64) -> String {
    let mut digits = String::new();
    let mut text = String::with_capacity(len + 64);
    while text.len() < len {
        while digits.len() < 63 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            digits.push_str(&format!("{seed:016x}"));
        }
        text.extend(digits.drain(..63));
        text.push('\n');
    }
    text.truncate(len);
    text
}

/// Run `f` on a thread, so that a deadlock fails the test instead of hanging the suite.
fn within_deadline(f: impl FnOnce() + Send + 'static) {
    let (done, finished) = mpsc::channel();
    let worker = thread::spawn(move || {
        f();
        let _ = done.send(());
    });
    match finished.recv_timeout(Duration::from_secs(120)) {
        Ok(()) => {}
        Err(RecvTimeoutError::Timeout) => panic!("the reader hung"),
        Err(RecvTimeoutError::Disconnected) => {
            std::panic::resume_unwind(worker.join().unwrap_err())
        }
    }
}

/// The loose object file of `path` at HEAD, made writable: git writes them read-only.
#[allow(clippy::permissions_set_readonly_false)]
fn loose_object(repo: &Repo, path: &str) -> PathBuf {
    let id = repo.git(&["rev-parse", &format!("HEAD:{path}")]);
    let (dir, file) = id.trim().split_at(2);
    let object = repo.path().join(".git/objects").join(dir).join(file);
    let mut permissions = fs::metadata(&object).unwrap().permissions();
    permissions.set_readonly(false);
    fs::set_permissions(&object, permissions).unwrap();
    object
}

/// Whether `git cat-file --batch`, asked for `path` at HEAD, exits with an error.
fn kills_the_batch_process(repo: &Repo, path: &str) -> bool {
    let id = repo.git(&["rev-parse", &format!("HEAD:{path}")]);
    let mut child = Command::new("git")
        .args(["cat-file", "--batch"])
        .current_dir(repo.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(id.as_bytes())
        .unwrap();
    !child.wait_with_output().unwrap().status.success()
}

#[test]
fn gate_202_a_large_base_is_read_whole() {
    let repo = empty_repo();
    let mut files: Vec<(String, String)> = (0..2000)
        .map(|i| (format!("base/{i:04}.md"), hex_lines(4096, i + 1)))
        .collect();
    // In the middle, so that reads follow the empty file and the large one.
    files.insert(1000, ("empty.md".to_string(), String::new()));
    files.insert(1001, ("large.md".to_string(), hex_lines(1 << 20, 5000)));
    for (path, content) in &files {
        repo.write(path, content);
    }
    repo.commit("base");

    let root = repo.path().to_path_buf();
    within_deadline(move || {
        let tree = Git::new(&root).tree("HEAD").unwrap();
        assert_eq!(tree.paths().len(), files.len());
        for (path, committed) in &files {
            let read = tree.show(path).unwrap();
            assert!(
                read.as_bytes() == committed.as_bytes(),
                "{path}: read {} bytes, committed {}",
                read.len(),
                committed.len()
            );
        }
    });
}

#[test]
fn gate_203_the_reader_goes_on_after_a_file_it_cant_read() {
    let repo = empty_repo();
    let c = "the content of c\n";
    repo.write("a.md", &hex_lines(1 << 20, 1));
    repo.write("b.md", "the content of b\n");
    repo.write("c.md", c);
    repo.commit("base");

    // Damage in the middle leaves the header readable, so git exits instead of saying `missing`.
    let a = loose_object(&repo, "a.md");
    let mut bytes = fs::read(&a).unwrap();
    let middle = bytes.len() / 2;
    for byte in &mut bytes[middle..middle + 1024] {
        *byte = !*byte;
    }
    fs::write(&a, bytes).unwrap();
    assert!(kills_the_batch_process(&repo, "a.md"));
    fs::remove_file(loose_object(&repo, "b.md")).unwrap();

    let root = repo.path().to_path_buf();
    within_deadline(move || {
        let tree = Git::new(&root).tree("HEAD").unwrap();
        for path in ["a.md", "b.md"] {
            let error = match tree.show(path) {
                Ok(read) => panic!("{path}: read {} bytes, expected an error", read.len()),
                Err(error) => format!("{error:#}"),
            };
            assert!(error.contains(path), "{path} is not named in: {error}");
        }
        assert_eq!(tree.show("c.md").unwrap(), c);
    });
}

#[test]
fn a_file_that_is_not_utf8_is_read_as_git_show_reads_it() {
    let repo = empty_repo();
    fs::write(repo.path().join("latin1.md"), b"caf\xe9\n").unwrap();
    repo.commit("base");

    let git = Git::new(repo.path());
    let read = git.tree("HEAD").unwrap().show("latin1.md").unwrap();
    assert_eq!(read, "caf\u{fffd}\n");
    assert_eq!(read, git.show("HEAD", "latin1.md").unwrap());
}
