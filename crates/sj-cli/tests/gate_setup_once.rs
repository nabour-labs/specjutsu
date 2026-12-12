//! GATE-089 (gate-verify-monorepo-fixes): a workspace install runs once per base run.
//!
//! A fake `pnpm` on PATH logs each call with its folder and stands in for vitest: a package's
//! test passes only when its `src/x.ts` holds the fix. `./prepare.sh` in a package logs its
//! folder too. Unix only.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

#[cfg(unix)]
use std::path::Path;

#[cfg(unix)]
use assert_cmd::Command;
#[cfg(unix)]
use support::Repo;

#[cfg(unix)]
const PACKAGES: [(&str, &str, &str); 4] = [
    ("a", "X-002", "pnpm install --frozen-lockfile"),
    ("b", "X-003", "pnpm install --frozen-lockfile"),
    ("c", "X-004", "./prepare.sh"),
    ("d", "X-005", "./prepare.sh"),
];

#[cfg(unix)]
fn write(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

#[cfg(unix)]
fn executable(p: &Path, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, body).unwrap();
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(unix)]
const SPEC: &str = "## Requirements\n\n### Requirement: X\nThe system SHALL x.\n\n\
    #### Scenario: X-001 Base\n- **WHEN** x\n- **THEN** y\n";

#[cfg(unix)]
const PNPM: &str = r#"#!/bin/sh
echo "$1 $2 $PWD" >> "$FAKE_LOG"
[ "$1" = install ] && exit 0
out=""
for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
name=$(sed -n 's/.*it("\([^"]*\)".*/\1/p' src/x.test.ts)
if grep -q fixed src/x.ts; then
  body="<testcase classname=\"src/x.test.ts\" name=\"$name\"/>"
  code=0
else
  body="<testcase classname=\"src/x.test.ts\" name=\"$name\"><failure message=\"not fixed\"/></testcase>"
  code=1
fi
printf '<testsuites><testsuite name="vitest">%s</testsuite></testsuites>' "$body" > "$out"
exit $code
"#;

#[cfg(unix)]
#[test]
fn gate_089_workspace_packages_share_one_install() {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    let r = repo.path();
    let mut config = String::from("schema = 1\n");
    for (p, _, setup) in PACKAGES {
        config.push_str(&format!(
            "\n[[package]]\npath = \"packages/{p}\"\nsources = [\"packages/{p}/src/**\"]\n\n\
             [[package.suite]]\nrunner = \"vitest\"\ntests = [\"packages/{p}/src/**/*.test.ts\"]\n\
             setup = \"{setup}\"\n"
        ));
        write(
            r,
            &format!("packages/{p}/src/x.ts"),
            "export const x = 'buggy'\n",
        );
        write(r, &format!("packages/{p}/package.json"), "{}\n");
        executable(
            &r.join(format!("packages/{p}/prepare.sh")),
            "#!/bin/sh\necho \"prepare $PWD\" >> \"$FAKE_LOG\"\n",
        );
    }
    write(r, "specjutsu.toml", &config);
    write(r, "pnpm-lock.yaml", "");
    write(r, "pnpm-workspace.yaml", "packages:\n  - packages/*\n");
    write(r, "package.json", "{}\n");
    write(r, "openspec/specs/x/spec.md", SPEC);
    repo.commit("base");
    repo.branch("feature");

    let mut spec = String::from(SPEC);
    for (p, id, _) in PACKAGES {
        spec.push_str(&format!(
            "\n#### Scenario: {id} Package {p}\n- **WHEN** x\n- **THEN** y\n"
        ));
        write(
            r,
            &format!("packages/{p}/src/x.test.ts"),
            &format!("it(\"{id} package {p}\", () => {{ expect(x).toBe('fixed') }})\n"),
        );
        write(
            r,
            &format!("packages/{p}/src/x.ts"),
            "export const x = 'fixed'\n",
        );
    }
    write(r, "openspec/specs/x/spec.md", &spec);
    repo.commit("X-002..005");

    let bin = tempfile::tempdir().unwrap();
    executable(&bin.path().join("pnpm"), PNPM);
    let log = bin.path().join("calls.log");
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--base", "main", "--root"])
        .arg(r)
        .env("PATH", path)
        .env("FAKE_LOG", &log)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let calls: Vec<String> = std::fs::read_to_string(&log)
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect();
    assert!(
        out.status.success(),
        "{stdout}\n{}\n{calls:#?}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        stdout.starts_with("gate: pass — 4 scenarios proven (4 red:assert)\n"),
        "{stdout}"
    );

    let installs: Vec<&String> = calls
        .iter()
        .filter(|c| c.starts_with("install --frozen-lockfile"))
        .collect();
    assert_eq!(installs.len(), 1, "{calls:#?}");
    // The install ran in the base worktree's root folder, not a package folder.
    let install_dir = installs[0].rsplit(' ').next().unwrap();
    assert!(
        install_dir.ends_with("/base") && !install_dir.contains("/packages/"),
        "{calls:#?}"
    );
    for p in ["c", "d"] {
        let n = calls
            .iter()
            .filter(|c| c.starts_with("prepare ") && c.ends_with(&format!("/packages/{p}")))
            .count();
        assert_eq!(n, 1, "{calls:#?}");
    }
    for p in ["a", "b", "c", "d"] {
        assert!(
            calls
                .iter()
                .any(|c| c.starts_with("exec vitest") && c.ends_with(&format!("/packages/{p}"))),
            "{calls:#?}"
        );
    }
}
