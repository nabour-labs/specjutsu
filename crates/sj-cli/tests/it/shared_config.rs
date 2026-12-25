//! CONF-101, CONF-102, CONF-104 and CONF-106 to CONF-109 (specjutsu/changes/shared-specs-read):
//! the `[shared]` table and its errors.

use std::process::Output;

use assert_cmd::Command;

use crate::base_read_errors::text;
use crate::shared_support::{config, mount, trace, AUTH_SPEC};
use crate::support::Repo;

const SHARED_AUTH: (&str, &str) = ("specjutsu/specs/auth/spec.md", AUTH_SPEC);

/// Exit 2, with every one of `needles` on stderr.
fn assert_refused(out: &Output, needles: &[&str]) {
    let all = text(out);
    assert_eq!(out.status.code(), Some(2), "{all}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    for needle in needles {
        assert!(stderr.contains(needle), "no `{needle}` on stderr:\n{all}");
    }
}

#[test]
fn conf_101_a_shared_table_without_a_key_is_refused() {
    let repo = Repo::with_lib("");
    mount(&repo, "contract", &[SHARED_AUTH]);

    repo.write("specjutsu.toml", &config("path = \"contract\"\n"));
    repo.commit("main: a shared table without capabilities");
    assert_refused(&trace(&repo), &["`capabilities`"]);

    repo.write("specjutsu.toml", &config("capabilities = [\"auth\"]\n"));
    repo.commit("main: a shared table without a path");
    assert_refused(&trace(&repo), &["`path`"]);
}

#[test]
fn conf_102_a_capability_the_shared_specs_lack_is_refused() {
    let repo = Repo::with_lib("");
    mount(&repo, "contract", &[SHARED_AUTH]);
    repo.write(
        "specjutsu.toml",
        &config("path = \"contract\"\ncapabilities = [\"atuh\"]\n"),
    );
    repo.commit("main: a misspelled capability");

    assert_refused(&trace(&repo), &["atuh", "contract"]);

    // The capability the shared specs do have is no error.
    repo.write(
        "specjutsu.toml",
        &config("path = \"contract\"\ncapabilities = [\"auth\"]\n"),
    );
    let out = trace(&repo);
    assert_ne!(out.status.code(), Some(2), "{}", text(&out));
}

#[test]
fn conf_104_a_plain_folder_is_not_a_shared_submodule() {
    let repo = Repo::with_lib("");
    repo.write("contract/specjutsu/specs/auth/spec.md", AUTH_SPEC);
    repo.write(
        "specjutsu.toml",
        &config("path = \"contract\"\ncapabilities = [\"auth\"]\n"),
    );
    repo.commit("main: contract is a committed folder");

    assert_refused(&trace(&repo), &["contract", "is not a git submodule"]);
}

/// A `specjutsu.toml` that shares `auth` from `path`, with `spec_root`, or without one.
fn config_at(spec_root: Option<&str>, path: &str) -> String {
    let line = spec_root.map_or(String::new(), |r| format!("spec_root = \"{r}\"\n"));
    config(&format!("path = \"{path}\"\ncapabilities = [\"auth\"]\n"))
        .replace("spec_root = \"openspec\"\n", &line)
}

/// A repo whose `main` has `config_at(spec_root, path)` and the submodule `path`, which holds at
/// each of `files` a shared spec with a scenario with no ID. Returns it with the spec repository.
fn unnumbered(spec_root: Option<&str>, path: &str, files: &[&str]) -> (Repo, Repo) {
    let repo = Repo::with_lib("");
    if path == "openspec" {
        // The submodule takes the place of the folder every fixture repo starts with.
        repo.git(&["rm", "-q", "-r", "openspec"]);
        repo.commit("main: no openspec folder");
    }
    let spec = format!(
        "{AUTH_SPEC}\n#### Scenario: Unnumbered\n- **WHEN** a password is wrong\n\
         - **THEN** it locks\n"
    );
    let files: Vec<(&str, &str)> = files.iter().map(|f| (*f, spec.as_str())).collect();
    let specs = mount(&repo, path, &files);
    repo.write("specjutsu.toml", &config_at(spec_root, path));
    repo.commit("main: share auth");
    (repo, specs)
}

/// `sj <args> --root <repo>`.
fn run(repo: &Repo, args: &[&str]) -> Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .output()
        .unwrap()
}

/// What changed in the submodule at `path`, or `None` when every file there is as committed.
fn changed(repo: &Repo, path: &str) -> Option<String> {
    let status = repo.git(&["-C", path, "status", "--porcelain", "--untracked-files=all"]);
    (!status.is_empty()).then(|| format!("changed under `{path}`:\n{status}"))
}

/// What `sj <args>` did wrong: anything but exit 2 with every one of `needles` on stderr and no
/// file under the submodule `path` changed.
fn not_refused(repo: &Repo, path: &str, args: &[&str], needles: &[&str]) -> Vec<String> {
    let out = run(repo, args);
    let mut wrong = Vec::new();
    let stderr = String::from_utf8_lossy(&out.stderr);
    if out.status.code() != Some(2) || needles.iter().any(|n| !stderr.contains(n)) {
        wrong.push(format!(
            "`sj {}`: want exit 2 naming {needles:?}, got {:?}\n{}",
            args.join(" "),
            out.status.code(),
            text(&out)
        ));
    }
    wrong.extend(changed(repo, path));
    wrong
}

/// What `sj <args>` did wrong where nothing overlaps: anything but exit 0 with no file under the
/// submodule `path` changed.
fn not_accepted(repo: &Repo, path: &str, args: &[&str]) -> Vec<String> {
    let out = run(repo, args);
    let mut wrong = Vec::new();
    if out.status.code() != Some(0) {
        wrong.push(format!(
            "`sj {}`: want exit 0, got {:?}\n{}",
            args.join(" "),
            out.status.code(),
            text(&out)
        ));
    }
    wrong.extend(changed(repo, path));
    wrong
}

/// The lines of `wrong`, each under the case it belongs to.
fn under(case: &str, wrong: Vec<String>) -> impl Iterator<Item = String> + '_ {
    wrong.into_iter().map(move |w| format!("{case}: {w}"))
}

/// The shared spec at the submodule's root.
const AT_ROOT: &str = "specs/auth/spec.md";
/// The shared spec in the submodule's `specjutsu/`.
const IN_SPECJUTSU: &str = "specjutsu/specs/auth/spec.md";

#[test]
fn conf_106_a_spec_root_inside_the_shared_folder_is_refused() {
    let mut wrong: Vec<String> = Vec::new();
    // Each spec root, with the layout whose scenario it would number.
    for (spec_root, file) in [
        ("contract", AT_ROOT),
        ("contract/specjutsu", IN_SPECJUTSU),
        ("Contract", AT_ROOT),
    ] {
        let case = format!("spec_root `{spec_root}`");
        let (repo, _specs) = unnumbered(Some(spec_root), "contract", &[file]);
        for args in [&["ids", "--write"][..], &["trace"]] {
            let needles = ["spec_root", spec_root, "contract"];
            wrong.extend(under(&case, not_refused(&repo, "contract", args, &needles)));
        }
    }
    // A folder whose name only starts like the shared one is not under it.
    let (repo, _specs) = unnumbered(Some("contracts"), "contract", &[AT_ROOT]);
    wrong.extend(under(
        "spec_root `contracts`",
        not_accepted(&repo, "contract", &["ids", "--write"]),
    ));

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn conf_107_a_shared_folder_inside_the_spec_roots_specs_or_changes_is_refused() {
    let mut wrong: Vec<String> = Vec::new();
    // `specs/auth` makes `auth` a shared capability; a spec root around the submodule also reads
    // it, and reads `add-auth/specs/auth` as an open change where the submodule is `changes/`.
    let in_changes = [AT_ROOT, "add-auth/specs/auth/spec.md"];
    for (spec_root, path, files) in [
        ("specjutsu", "specjutsu/specs", &[AT_ROOT][..]),
        ("specjutsu", "specjutsu/changes/pay", &[AT_ROOT]),
        ("specjutsu", "specjutsu/specs/pay", &[AT_ROOT]),
        ("specjutsu", "specjutsu/changes", &in_changes),
        // Paths are compared ignoring case, on a disk that doesn't ignore it too.
        ("Specjutsu", "specjutsu/specs", &[AT_ROOT]),
        ("specjutsu", "specjutsu/Changes/pay", &[AT_ROOT]),
    ] {
        let case = format!("spec_root `{spec_root}`, path `{path}`");
        let (repo, _specs) = unnumbered(Some(spec_root), path, files);
        for args in [&["ids", "--write"][..], &["trace"]] {
            let needles = ["spec_root", spec_root, path];
            wrong.extend(under(&case, not_refused(&repo, path, args, &needles)));
        }
    }
    // Elsewhere in the spec root, and beside `specs/`, is no overlap.
    for path in ["specjutsu/contract", "specjutsu/specs-shared"] {
        let (repo, _specs) = unnumbered(Some("specjutsu"), path, &[AT_ROOT]);
        wrong.extend(under(
            &format!("path `{path}`"),
            not_accepted(&repo, path, &["ids", "--write"]),
        ));
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn conf_108_the_default_spec_root_is_held_to_the_same_rule() {
    let mut wrong: Vec<String> = Vec::new();
    // With no `specjutsu/` folder the default is `openspec`; a shared `specjutsu` is in the
    // default's own place.
    for path in ["openspec", "specjutsu", "specjutsu/specs"] {
        let (repo, _specs) = unnumbered(None, path, &[AT_ROOT]);
        wrong.extend(under(
            &format!("no spec_root, path `{path}`"),
            not_refused(&repo, path, &["ids", "--write"], &["set `spec_root`", path]),
        ));
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn conf_109_a_spec_root_given_by_flag_is_held_to_the_same_rule() {
    let mut wrong: Vec<String> = Vec::new();
    // Each way to name the shared folder, or a folder under it, on the command line.
    for (flag, file) in [
        ("contract", AT_ROOT),
        ("contract/specjutsu", IN_SPECJUTSU),
        ("Contract", AT_ROOT),
        ("contract/", AT_ROOT),
        ("./contract", AT_ROOT),
        ("openspec/../contract", AT_ROOT),
        ("an absolute path", AT_ROOT),
    ] {
        let (repo, _specs) = unnumbered(Some("openspec"), "contract", &[file]);
        let flag = if flag == "an absolute path" {
            repo.path().join("contract").to_str().unwrap().to_string()
        } else {
            flag.to_string()
        };
        let args = ["ids", "--write", "--spec-root", &flag];
        wrong.extend(not_refused(&repo, "contract", &args, &["contract"]));
    }
    // Every other command that takes the flag.
    // `ids rebase` gets the layout it reads nothing of under `contract`, so only the refusal stops
    // it.
    for (command, file) in [
        (&["trace"][..], AT_ROOT),
        (&["spec", "new", "add-lock"], AT_ROOT),
        (&["ids", "prefixes", "--write"], AT_ROOT),
        (&["ids", "rebase", "--base", "main"], IN_SPECJUTSU),
    ] {
        let (repo, _specs) = unnumbered(Some("openspec"), "contract", &[file]);
        let args = [command, &["--spec-root", "contract"]].concat();
        wrong.extend(not_refused(&repo, "contract", &args, &["contract"]));
    }
    // The other overlap: the flag puts the shared folder in the spec root's `specs/`.
    let path = "specjutsu/specs";
    let (repo, _specs) = unnumbered(Some("openspec"), path, &[AT_ROOT]);
    let args = ["ids", "--write", "--spec-root", "specjutsu"];
    wrong.extend(not_refused(&repo, path, &args, &["specjutsu", path]));
    // The spec root in effect is the flag's: it overrides one that would overlap.
    let (repo, _specs) = unnumbered(Some("contract"), "contract", &[AT_ROOT]);
    let args = ["ids", "--write", "--spec-root", "openspec"];
    wrong.extend(under(
        "`specjutsu.toml` overlaps and the flag doesn't",
        not_accepted(&repo, "contract", &args),
    ));

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Makes `link` under `repo`'s root a symlink to `target`, which a relative path reads from the
/// link's own folder.
#[cfg(unix)]
fn symlink(repo: &Repo, target: impl AsRef<std::path::Path>, link: &str) {
    let link = repo.path().join(link);
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(target, link).unwrap();
}

// `sj spec new` makes the folders it writes to, so a spec root that isn't there yet is one it
// writes to all the same.
#[cfg(unix)]
#[test]
fn conf_109_a_spec_root_not_there_yet_is_followed_through_the_symlinks_in_its_path() {
    let mut wrong: Vec<String> = Vec::new();
    // A link to the repo itself, made here so that an absolute path goes through one on every
    // system.
    let elsewhere = tempfile::tempdir().unwrap();
    for flag in [
        // Through the link to the repo.
        "{link}/contract",
        "{link}/contract/new",
        // Through a link to the shared folder.
        "lnk/new",
        "lnk/new/deeper",
        // `..` after a link is the parent of the link's target, here the shared folder.
        "deep/../new",
        // `..` after a folder that isn't there.
        "gone/../contract/new",
        "gone/../lnk/new",
    ] {
        let (repo, _specs) = unnumbered(Some("openspec"), "contract", &[AT_ROOT]);
        symlink(&repo, "contract", "lnk");
        symlink(&repo, "contract/specs", "deep");
        let link = elsewhere.path().join("repo");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(repo.path(), &link).unwrap();
        let spec_root = flag.replace("{link}", link.to_str().unwrap());
        let args = ["spec", "new", "add-lock", "--spec-root", &spec_root];
        wrong.extend(under(
            &format!("--spec-root {flag}"),
            not_refused(&repo, "contract", &args, &["spec_root", "contract"]),
        ));
    }
    // The same spec root from `specjutsu.toml`.
    let (repo, _specs) = unnumbered(Some("lnk/new"), "contract", &[AT_ROOT]);
    symlink(&repo, "contract", "lnk");
    let args = ["spec", "new", "add-lock"];
    wrong.extend(under(
        "spec_root `lnk/new`",
        not_refused(
            &repo,
            "contract",
            &args,
            &["spec_root", "lnk/new", "contract"],
        ),
    ));
    // A folder that isn't there and leads nowhere near the shared one is no overlap.
    for flag in ["fresh/new", "out/new", "gone/../fresh"] {
        let (repo, _specs) = unnumbered(Some("openspec"), "contract", &[AT_ROOT]);
        symlink(&repo, "openspec", "out");
        let args = ["spec", "new", "add-lock", "--spec-root", flag];
        wrong.extend(under(
            &format!("--spec-root {flag}"),
            not_accepted(&repo, "contract", &args),
        ));
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[cfg(unix)]
#[test]
fn conf_106_specs_or_changes_that_link_into_the_shared_folder_are_refused() {
    let mut wrong: Vec<String> = Vec::new();
    // The link in the spec root `own`, what it leads to, and the shared spec that `sj ids --write`
    // would number through it.
    let in_changes = "changes/add-auth/specs/auth/spec.md";
    for (link, target, file) in [
        ("own/specs", "../contract/specs", AT_ROOT),
        ("own/specs", "../contract/specjutsu/specs", IN_SPECJUTSU),
        ("own/changes", "../contract/changes", in_changes),
        ("own/changes", "../contract", "add-auth/specs/auth/spec.md"),
    ] {
        // The spec root from the flag, and from `specjutsu.toml`.
        for flag in [true, false] {
            let case = format!("`{link}` -> `{target}`, by flag: {flag}");
            // `auth` is shared whatever the link leads to.
            let files = if file == IN_SPECJUTSU {
                vec![file]
            } else {
                vec![AT_ROOT, file]
            };
            let spec_root = if flag { "openspec" } else { "own" };
            let (repo, _specs) = unnumbered(Some(spec_root), "contract", &files);
            symlink(&repo, target, link);
            let flags: &[&str] = if flag { &["--spec-root", "own"] } else { &[] };
            for command in [&["ids", "--write"][..], &["trace"]] {
                let args = [command, flags].concat();
                let needles = ["spec_root", "own", "contract"];
                wrong.extend(under(
                    &case,
                    not_refused(&repo, "contract", &args, &needles),
                ));
            }
        }
    }
    // The default spec root, `openspec`.
    let (repo, _specs) = unnumbered(None, "contract", &[AT_ROOT]);
    std::fs::remove_dir_all(repo.path().join("openspec/specs")).ok();
    symlink(&repo, "../contract/specs", "openspec/specs");
    wrong.extend(under(
        "no spec_root, `openspec/specs` -> `../contract/specs`",
        not_refused(
            &repo,
            "contract",
            &["ids", "--write"],
            &["spec_root", "contract"],
        ),
    ));
    // Links that lead elsewhere are no overlap.
    let (repo, _specs) = unnumbered(Some("own"), "contract", &[AT_ROOT]);
    repo.write("kept/specs/.gitkeep", "");
    repo.write("kept/changes/.gitkeep", "");
    symlink(&repo, "../kept/specs", "own/specs");
    symlink(&repo, "../kept/changes", "own/changes");
    wrong.extend(under(
        "`own/specs` and `own/changes` -> `kept`",
        not_accepted(&repo, "contract", &["ids", "--write"]),
    ));

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[cfg(unix)]
#[test]
fn conf_107_specs_or_changes_that_link_to_a_folder_holding_the_shared_one_are_refused() {
    let mut wrong: Vec<String> = Vec::new();
    let path = "vendor/contract";
    for link in ["own/specs", "own/changes"] {
        let (repo, _specs) = unnumbered(Some("own"), path, &[AT_ROOT]);
        symlink(&repo, "../vendor", link);
        for args in [&["ids", "--write"][..], &["trace"]] {
            let needles = ["spec_root", "own", path];
            wrong.extend(under(
                &format!("`{link}` -> `../vendor`"),
                not_refused(&repo, path, args, &needles),
            ));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What `sj doctor` did wrong on `repo`, whose `spec_root` overlaps the submodule `path`: anything
/// but exit 1 with a report that has the overlap as a problem of its own, beside the package
/// `extra` with no runner, and no file under `path` changed.
fn not_listed(repo: &Repo, spec_root: &str, path: &str) -> Vec<String> {
    let toml = std::fs::read_to_string(repo.path().join("specjutsu.toml")).unwrap();
    repo.write(
        "specjutsu.toml",
        &format!("{toml}\n[[package]]\npath = \"extra\"\nsources = []\n"),
    );
    let out = run(repo, &["doctor"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let listed = stdout.lines().any(|l| {
        ["spec_root", spec_root, path, "shared.path"]
            .iter()
            .all(|n| l.contains(n))
    });
    let mut wrong = Vec::new();
    if out.status.code() != Some(1)
        || !stdout.starts_with("doctor: ")
        || !listed
        || !stdout.lines().any(|l| l == "no runner: extra")
    {
        wrong.push(format!(
            "`sj doctor`: want exit 1 listing the overlap and `no runner: extra`, got {:?}\n{}",
            out.status.code(),
            text(&out)
        ));
    }
    wrong.extend(changed(repo, path));
    wrong
}

#[test]
fn conf_106_doctor_lists_an_overlapping_spec_root_as_one_of_its_problems() {
    let mut wrong: Vec<String> = Vec::new();
    // Inside the shared folder, around it, and by default.
    for (set, spec_root, path) in [
        (Some("contract"), "contract", "contract"),
        (Some("specjutsu"), "specjutsu", "specjutsu/specs"),
        (None, "openspec", "openspec"),
    ] {
        let (repo, _specs) = unnumbered(set, path, &[AT_ROOT]);
        wrong.extend(under(
            &format!("spec_root {set:?}, path `{path}`"),
            not_listed(&repo, spec_root, path),
        ));
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
