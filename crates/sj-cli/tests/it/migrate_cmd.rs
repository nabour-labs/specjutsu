//! `sj migrate` scenarios (specjutsu/changes/tool-migration).

use crate::support;

use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;

const SPEC: &str = "# math Specification

## Purpose
Math.

## Requirements

### Requirement: Add
The system SHALL add.

#### Scenario: Adds two numbers
- **WHEN** 1 and 2 are added
- **THEN** the result is 3

#### Scenario: Adds zero
- **WHEN** 0 is added
- **THEN** the number is unchanged
";

const CONFIG_YAML: &str = "schema: spec-driven

# Project context.
context: |
  Demo is a small crate.
  Tests never call the network.

rules:
  tasks:
    - Each task names the scenario IDs it covers
    - \"Commit the failing test first\"

operations:
  apply:
    guidance:
      - Run the tests before marking a task done
";

fn openspec_skill(name: &str) -> String {
    format!(
        "---\nname: {name}\ndescription: Generated.\nlicense: MIT\nmetadata:\n  author: openspec\n  version: \"1.0\"\n  generatedBy: \"1.14.0\"\n---\n\nBody.\n"
    )
}

const SETTINGS: &str = r#"{
  "extraKnownMarketplaces": {
    "superpowers-marketplace": {
      "source": {
        "source": "github",
        "repo": "obra/superpowers-marketplace"
      }
    }
  },
  "enabledPlugins": {
    "superpowers@superpowers-marketplace": true
  },
  "permissions": {
    "deny": [
      "Skill(superpowers:brainstorming)",
      "Skill(superpowers:writing-plans)",
      "Skill(superpowers:executing-plans)",
      "Edit(/docs/superpowers/**)"
    ]
  },
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Edit|Write",
        "hooks": [
          {
            "type": "command",
            "command": "node scripts/hooks/require-worktree.mjs"
          }
        ]
      }
    ]
  }
}
"#;

/// A Cargo project using OpenSpec (generated skills and commands, a project skill) and
/// Superpowers, committed.
fn openspec_repo() -> support::Repo {
    let repo = support::Repo::with_lib("");
    repo.write("openspec/specs/math/spec.md", SPEC);
    repo.write("openspec/changes/.gitkeep", "");
    repo.write("openspec/config.yaml", CONFIG_YAML);
    for agent in [".claude", ".agents"] {
        for skill in ["openspec-propose", "openspec-apply-change"] {
            repo.write(
                &format!("{agent}/skills/{skill}/SKILL.md"),
                &openspec_skill(skill),
            );
        }
    }
    repo.write(
        ".claude/commands/opsx/propose.md",
        "---\nname: \"OPSX: Propose\"\ndescription: \"Propose\"\n---\n\nBody.\n",
    );
    repo.write(
        ".claude/skills/deploy/SKILL.md",
        "---\nname: deploy\ndescription: Deploy the app.\n---\n\nRun the deploy.\n",
    );
    repo.write(
        ".claude/skills/openspec-notes/SKILL.md",
        "---\nname: openspec-notes\ndescription: Our own notes skill.\n---\n\nNotes.\n",
    );
    repo.write(".claude/settings.json", SETTINGS);
    repo.write("docs/superpowers/plans/2026-01-01-plan.md", "# Plan\n");
    repo.commit("openspec project");
    repo
}

/// Copy a folder without its `.git`: after a commit, git's background maintenance can still be
/// deleting its lock file there, so a listed file may be gone before it is copied.
fn copy(from: &Path, to: &Path) {
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        if e.file_name() == ".git" {
            continue;
        }
        let dest = to.join(e.file_name());
        if e.path().is_dir() {
            std::fs::create_dir_all(&dest).unwrap();
            copy(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).unwrap();
        }
    }
}

/// A Cargo project using Spec Kit: the import fixture, a manifest and the skill it lists.
fn speckit_repo() -> support::Repo {
    let repo = support::Repo::with_lib("");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../sj-core/tests/fixtures/speckit");
    copy(&fixture, repo.path());
    repo.write(
        ".specify/integrations/claude.manifest.json",
        r#"{
  "integration": "claude",
  "version": "1.0.7",
  "files": {
    ".claude/skills/speckit-plan/SKILL.md": "0000"
  }
}
"#,
    );
    repo.write(
        ".claude/skills/speckit-plan/SKILL.md",
        "---\nname: \"speckit-plan\"\ndescription: \"Plan.\"\n---\n\nBody.\n",
    );
    repo.commit("spec kit project");
    repo
}

fn migrate(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.arg("migrate").args(args).arg("--root").arg(root);
    c
}

fn status(repo: &support::Repo) -> String {
    repo.git(&["status", "--porcelain", "--untracked-files=all"])
}

#[test]
fn mig_001_preview_changes_nothing() {
    let repo = openspec_repo();
    migrate(
        repo.path(),
        &["--from", "openspec", "--from", "superpowers"],
    )
    .assert()
    .success()
    .stdout(predicate::str::starts_with(
        "migrate: openspec, superpowers (dry run; --write applies it)\n",
    ))
    .stdout(predicate::str::contains("create specjutsu.toml (adopt)\n"))
    .stdout(predicate::str::contains(
        "change openspec/specs/math/spec.md (2 IDs)\n",
    ))
    .stdout(predicate::str::contains(
        "create openspec/principles.md (from openspec/config.yaml)\n",
    ))
    .stdout(predicate::str::contains("remove openspec/config.yaml\n"))
    .stdout(predicate::str::contains(
        "remove .claude/skills/openspec-propose/SKILL.md (OpenSpec skill)\n",
    ))
    .stdout(predicate::str::contains(
        "remove .agents/skills/openspec-apply-change/SKILL.md (OpenSpec skill)\n",
    ))
    .stdout(predicate::str::contains(
        "remove .claude/commands/opsx/propose.md (OpenSpec command)\n",
    ))
    .stdout(predicate::str::contains(
        "change .claude/settings.json (remove Superpowers)\n",
    ))
    .stdout(predicate::str::contains(
        "review docs/superpowers/plans/2026-01-01-plan.md (kept)\n",
    ))
    .stdout(predicate::str::contains("create CLAUDE.md (adapter)\n"))
    .stdout(predicate::str::contains("deploy").not())
    .stdout(predicate::str::contains("openspec-notes").not());
    assert_eq!(status(&repo), "");
}

#[test]
fn mig_002_a_dirty_tree_blocks_the_write() {
    let repo = openspec_repo();
    repo.write("README.md", "# Demo\n");
    repo.commit("readme");
    repo.write("README.md", "# Demo, edited\n");
    migrate(repo.path(), &["--from", "openspec", "--write"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("commit or stash"))
        .stderr(predicate::str::contains("README.md"));
    assert_eq!(status(&repo), " M README.md\n");
}

#[test]
fn mig_003_openspec_agent_files_are_removed_spec_content_kept() {
    let repo = openspec_repo();
    migrate(repo.path(), &["--from", "openspec", "--write"])
        .assert()
        .stdout(predicate::str::starts_with("migrate: wrote openspec\n"));
    let root = repo.path();
    let spec = std::fs::read_to_string(root.join("openspec/specs/math/spec.md")).unwrap();
    assert_eq!(
        spec,
        SPEC.replace("Scenario: Adds two", "Scenario: MATH-001 Adds two")
            .replace("Scenario: Adds zero", "Scenario: MATH-002 Adds zero")
    );
    for gone in [
        ".claude/skills/openspec-propose",
        ".claude/skills/openspec-apply-change",
        ".claude/commands",
        ".agents",
        "openspec/config.yaml",
    ] {
        assert!(!root.join(gone).exists(), "{gone}");
    }
    assert!(root.join(".claude/skills/deploy/SKILL.md").is_file());
    assert!(root
        .join(".claude/skills/openspec-notes/SKILL.md")
        .is_file());
    let principles = std::fs::read_to_string(root.join("openspec/principles.md")).unwrap();
    assert_eq!(
        principles,
        "# Principles

Demo is a small crate.
Tests never call the network.

## Rules

### tasks

- Each task names the scenario IDs it covers
- Commit the failing test first

## Operations

### apply

#### guidance

- Run the tests before marking a task done
"
    );
}

#[test]
fn mig_004_spec_kit_files_go_only_after_a_good_import() {
    let repo = speckit_repo();
    let out = migrate(repo.path(), &["--from", "speckit", "--write"])
        .assert()
        .code(1)
        .stdout(predicate::str::starts_with("migrate: wrote speckit\n"))
        .stdout(predicate::str::contains(
            "import specs/001-chrome-ai-agent → 001-chrome-ai-agent (finished, 6 requirements, 5 scenarios, 3 gaps)\n",
        ))
        .get_output()
        .stdout
        .clone();
    let root = repo.path();
    assert!(root
        .join("openspec/specs/001-chrome-ai-agent/spec.md")
        .is_file());
    assert!(root
        .join("openspec/changes/archive/2026-09-27-001-chrome-ai-agent/proposal.md")
        .is_file());
    assert!(root.join("openspec/changes/002-history/tasks.md").is_file());
    assert_eq!(
        std::fs::read_to_string(root.join("openspec/principles.md")).unwrap(),
        repo.git(&["show", "HEAD:.specify/memory/constitution.md"])
    );
    for gone in [".specify", "specs", ".claude/skills/speckit-plan"] {
        assert!(!root.join(gone).exists(), "{gone}");
    }
    // The only validate errors are the import's open questions.
    let out = String::from_utf8(out).unwrap();
    let fails: Vec<&str> = out.lines().filter(|l| l.starts_with("fail")).collect();
    assert!(!fails.is_empty());
    for l in fails {
        assert!(l.contains("requirement FR-"), "{l}");
    }
}

#[test]
fn mig_005_a_failed_import_removes_nothing() {
    let repo = speckit_repo();
    repo.write("openspec/specs/001-chrome-ai-agent/spec.md", "ours\n");
    repo.commit("existing spec");
    migrate(repo.path(), &["--from", "speckit", "--write"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains(
            "already imported: 001-chrome-ai-agent",
        ));
    assert_eq!(status(&repo), "");
}

/// A target that no earlier import wrote: the import itself refuses to overwrite it.
#[test]
fn mig_005_an_existing_target_fails_the_import_and_removes_nothing() {
    let repo = speckit_repo();
    repo.write("openspec/principles.md", "ours\n");
    repo.commit("existing principles");
    migrate(repo.path(), &["--from", "speckit", "--write"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains(
            "would overwrite openspec/principles.md",
        ));
    for kept in [
        ".specify/memory/constitution.md",
        "specs/001-chrome-ai-agent/spec.md",
    ] {
        assert!(repo.path().join(kept).is_file(), "{kept}");
    }
    assert_eq!(read(&repo, "openspec/principles.md"), "ours\n");
    assert_eq!(status(&repo), "");
}

/// A committed Spec Kit project whose two unfinished features `sj import speckit --write`
/// has converted into `specjutsu/`, with the result committed.
fn imported_speckit_repo() -> support::Repo {
    let repo = support::Repo::with_lib("");
    repo.write("specjutsu.toml", "schema = 1\nspec_root = \"specjutsu\"\n");
    for (folder, title, when, then) in [
        (
            "001-token-expiry",
            "Token expiry",
            "it is checked at 200",
            "it is expired",
        ),
        (
            "002-refresh",
            "Refresh",
            "it is refreshed",
            "a new one is issued",
        ),
    ] {
        repo.write(
            &format!("specs/{folder}/spec.md"),
            &format!(
                "# Feature Specification: {title}\n\n\
                 **Created**: 2026-09-27\n\n\
                 ## User Scenarios & Testing\n\n\
                 ### User Story 1 - {title} (Priority: P1)\n\n\
                 Tokens.\n\n\
                 **Acceptance Scenarios**:\n\n\
                 1. **Given** a token, **When** {when}, **Then** {then}\n"
            ),
        );
        repo.write(&format!("specs/{folder}/tasks.md"), "- [ ] T001 Tokens\n");
    }
    repo.write(".specify/memory/constitution.md", "# Constitution\n");
    repo.commit("spec kit project");
    Command::cargo_bin("sj")
        .unwrap()
        .args(["import", "speckit", "--write", "--root"])
        .arg(repo.path())
        .assert()
        .success();
    for folder in ["001-token-expiry", "002-refresh"] {
        let change = repo.path().join("specjutsu/changes").join(folder);
        assert!(change.join("tasks.md").is_file(), "{folder}");
    }
    repo.commit("import");
    repo
}

#[test]
fn mig_029_migrating_after_an_import_says_what_to_do() {
    let repo = imported_speckit_repo();
    let error = "sj: already imported: 001-token-expiry, 002-refresh; sj migrate converts \
                 and removes Spec Kit in one step, so after sj import speckit remove \
                 .specify/ and the feature folders yourself";
    for args in [
        &["--from", "speckit", "--write"][..],
        &["--from", "speckit"][..],
    ] {
        let run = migrate(repo.path(), args).assert().code(2);
        let out = String::from_utf8(run.get_output().stdout.clone()).unwrap();
        let err = String::from_utf8(run.get_output().stderr.clone()).unwrap();
        assert!(err.lines().any(|l| l == error), "{args:?}:\n{err}");
        for line in out.lines().chain(err.lines()) {
            assert!(!line.contains("would overwrite"), "{args:?}: {line}");
        }
        assert_eq!(status(&repo), "", "{args:?}");
    }
}

#[test]
fn mig_006_project_hooks_survive_superpowers_removal() {
    let repo = openspec_repo();
    migrate(repo.path(), &["--from", "superpowers", "--write"])
        .assert()
        .stdout(predicate::str::contains(
            "review docs/superpowers/plans/2026-01-01-plan.md (kept)\n",
        ));
    let root = repo.path();
    let settings = std::fs::read_to_string(root.join(".claude/settings.json")).unwrap();
    assert!(!settings.contains("superpowers"), "{settings}");
    assert!(settings.contains("node scripts/hooks/require-worktree.mjs"));
    assert!(settings.contains("sj hook claude pre-edit"));
    assert!(settings.contains("sj hook claude session-start"));
    assert!(root
        .join("docs/superpowers/plans/2026-01-01-plan.md")
        .is_file());
}

#[test]
fn mig_007_a_migrated_project_is_ready_to_work() {
    let repo = openspec_repo();
    migrate(
        repo.path(),
        &["--from", "openspec", "--from", "superpowers", "--write"],
    )
    .assert()
    .success()
    .stdout(predicate::str::contains("doctor  ok\n"))
    .stdout(predicate::str::contains("validate ok\n"))
    .stdout(predicate::str::is_match(r"\ngit: \d+ created, \d+ changed, \d+ removed\n").unwrap())
    .stdout(predicate::str::ends_with("rollback: sj migrate --undo\n"));
    let root = repo.path();
    let toml = std::fs::read_to_string(root.join("specjutsu.toml")).unwrap();
    assert!(toml.contains("runner = \"cargo\""), "{toml}");
    let md = std::fs::read_to_string(root.join("CLAUDE.md")).unwrap();
    assert!(md.contains("<!-- specjutsu:begin -->"));
    assert!(root.join(".claude/skills/sj-apply/SKILL.md").is_file());

    let base = repo.git(&["rev-parse", "HEAD"]);
    repo.commit("chore: migrate to specjutsu");
    Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--base", base.trim(), "--root"])
        .arg(root)
        .assert()
        .success();
}

fn read(repo: &support::Repo, path: &str) -> String {
    std::fs::read_to_string(repo.path().join(path)).unwrap()
}

/// An Antigravity workflow as OpenSpec generates it: only a description, and a body that
/// runs the OpenSpec CLI.
fn opsx_workflow(what: &str) -> String {
    format!(
        "---\ndescription: \"{what}\"\n---\n\n{what}.\n\n1. Run `openspec status --change \"<name>\" --json`.\n"
    )
}

#[test]
fn mig_008_openspecs_antigravity_workflows_are_removed() {
    let repo = support::Repo::with_lib("");
    repo.write("openspec/specs/math/spec.md", SPEC);
    repo.write("openspec/changes/.gitkeep", "");
    repo.write(
        ".agents/workflows/opsx-propose.md",
        &opsx_workflow("Propose a change"),
    );
    repo.write(
        ".agents/workflows/opsx-apply.md",
        &opsx_workflow("Apply a change"),
    );
    let deploy = "---\ndescription: \"Deploy the app\"\n---\n\nRun `pnpm deploy`.\n";
    repo.write(".agents/workflows/deploy.md", deploy);
    let notes = "---\ndescription: \"Our notes on the OpenSpec workflow\"\n---\n\nRead `docs/notes.md` first.\n";
    repo.write(".agents/workflows/opsx-notes.md", notes);
    repo.commit("antigravity project");

    migrate(repo.path(), &["--from", "openspec"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "remove .agents/workflows/opsx-propose.md (OpenSpec workflow)\n",
        ))
        .stdout(predicate::str::contains(
            "remove .agents/workflows/opsx-apply.md (OpenSpec workflow)\n",
        ))
        .stdout(predicate::str::contains("deploy.md").not())
        .stdout(predicate::str::contains("opsx-notes.md").not());
    migrate(repo.path(), &["--from", "openspec", "--write"])
        .assert()
        .success();

    assert!(!repo
        .path()
        .join(".agents/workflows/opsx-propose.md")
        .exists());
    assert!(!repo.path().join(".agents/workflows/opsx-apply.md").exists());
    assert_eq!(read(&repo, ".agents/workflows/deploy.md"), deploy);
    assert_eq!(read(&repo, ".agents/workflows/opsx-notes.md"), notes);
}

#[test]
fn mig_010_detected_agents_get_their_adapters() {
    let repo = support::Repo::with_lib("");
    repo.write("openspec/specs/math/spec.md", SPEC);
    repo.write("openspec/changes/.gitkeep", "");
    repo.write("AGENTS.md", "# Agents\n\nProject rules.\n");
    repo.write(".cursor/rules/style.mdc", "Use tabs.\n");
    repo.commit("cursor project");

    migrate(repo.path(), &["--from", "openspec"])
        .assert()
        .success()
        .stdout(predicate::str::contains("change AGENTS.md (adapter)\n"))
        .stdout(predicate::str::contains(
            "create .cursor/hooks.json (adapter)\n",
        ));
    migrate(repo.path(), &["--from", "openspec", "--write"])
        .assert()
        .success();

    let agents = read(&repo, "AGENTS.md");
    assert!(
        agents.starts_with("# Agents\n\nProject rules.\n"),
        "{agents}"
    );
    assert!(agents.contains("sj next"), "{agents}");
    assert!(read(&repo, ".cursor/hooks.json").contains("sj hook cursor pre-edit"));
    assert!(repo
        .path()
        .join(".claude/skills/sj-apply/SKILL.md")
        .is_file());
    assert!(read(&repo, "CLAUDE.md").contains("sj next"));
}

/// MIG-011 (specjutsu/changes/migrate-ready): a pnpm + vitest OpenSpec project with Claude
/// settings, whose migration commit must pass the gate.
#[test]
fn mig_011_the_migration_commit_passes_the_gate() {
    let repo = support::Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write("package.json", r#"{"name":"root","private":true}"#);
    repo.write("pnpm-workspace.yaml", "packages:\n  - apps/*\n");
    repo.write("pnpm-lock.yaml", "lockfileVersion: '9.0'\n");
    repo.write(
        "apps/api/package.json",
        r#"{"name":"api","devDependencies":{"vitest":"^3.0.0"}}"#,
    );
    repo.write(
        "apps/api/src/math.ts",
        "export const add = (a, b) => a + b\n",
    );
    repo.write(".gitignore", "node_modules/\n");
    repo.write(
        ".claude/settings.json",
        "{\"permissions\":{\"allow\":[]}}\n",
    );
    repo.write("openspec/specs/math/spec.md", SPEC);
    repo.write("openspec/changes/.gitkeep", "");
    repo.write("openspec/config.yaml", CONFIG_YAML);
    repo.commit("openspec project");
    // Installed (ignored) dependencies, so `sj doctor` finds vitest.
    let bin = repo.path().join("node_modules/.bin/vitest");
    repo.write("node_modules/.bin/vitest", "#!/bin/sh\nexit 0\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    #[cfg(not(unix))]
    let _ = bin;

    migrate(repo.path(), &["--from", "openspec"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "change .gitignore (ignore the ledger)\n",
        ));
    migrate(repo.path(), &["--from", "openspec", "--write"])
        .assert()
        .success();
    let ignore = read(&repo, ".gitignore");
    assert!(
        ignore.lines().any(|l| l == ".specjutsu/ledger/"),
        "{ignore}"
    );
    let toml = read(&repo, "specjutsu.toml");
    assert!(
        toml.contains("setup = \"pnpm install --frozen-lockfile\""),
        "{toml}"
    );

    let base = repo.git(&["rev-parse", "HEAD"]);
    repo.commit("chore: migrate to specjutsu");
    Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--base", base.trim(), "--root"])
        .arg(repo.path())
        .assert()
        .success();
}

/// MIG-012 (specjutsu/changes/brownfield-adoption): a capability without IDs gets the short
/// prefix `sj ids prefixes` suggests, pinned in `specjutsu.toml` before IDs are assigned.
#[test]
fn mig_012_openspec_capabilities_get_short_prefixes() {
    let repo = openspec_repo();
    repo.write(
        "openspec/specs/distribution/spec.md",
        &SPEC.replace("# math Specification", "# distribution Specification"),
    );
    repo.commit("distribution capability");
    migrate(repo.path(), &["--from", "openspec", "--write"])
        .assert()
        .success();
    let config = sj_core::config::load(repo.path()).unwrap();
    assert_eq!(
        config.id_prefixes.get("distribution").map(String::as_str),
        Some("DIST")
    );
    let spec = read(&repo, "openspec/specs/distribution/spec.md");
    let first = spec
        .lines()
        .find(|l| l.starts_with("#### Scenario:"))
        .unwrap();
    assert_eq!(first, "#### Scenario: DIST-001 Adds two numbers");
}

/// The project settings above a committed `specjutsu.toml`'s `[ids.prefixes]` part.
const CONFIG_HEAD: &str =
    "# project settings\nschema = 1\nspec_root = \"openspec\"\nmode = \"strict\"\n";

/// What `sj migrate --from openspec` did to a repo with a committed `specjutsu.toml`.
struct ExistingConfigRun {
    /// Stdout of the preview run.
    preview: String,
    /// `git status --porcelain` right after the preview.
    status_after_preview: String,
    /// `specjutsu.toml` after the `--write` run.
    config: String,
    /// The first scenario heading of the distribution spec after the `--write` run.
    first_scenario: String,
}

/// MIG-012 with a `specjutsu.toml` already committed: previews, then writes, a migration of
/// a repo whose config is `CONFIG_HEAD` followed by `table`, its `[ids.prefixes]` part, if any.
fn existing_config_case(table: &str) -> ExistingConfigRun {
    let repo = openspec_repo();
    repo.write("specjutsu.toml", &format!("{CONFIG_HEAD}{table}"));
    repo.write(
        "openspec/specs/distribution/spec.md",
        &SPEC.replace("# math Specification", "# distribution Specification"),
    );
    repo.commit("config and distribution capability");
    let preview = migrate(repo.path(), &["--from", "openspec"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let status_after_preview = status(&repo);
    migrate(repo.path(), &["--from", "openspec", "--write"])
        .assert()
        .success();
    let spec = read(&repo, "openspec/specs/distribution/spec.md");
    let first_scenario = spec
        .lines()
        .find(|l| l.starts_with("#### Scenario:"))
        .unwrap()
        .to_string();
    ExistingConfigRun {
        preview: String::from_utf8(preview).unwrap(),
        status_after_preview,
        config: read(&repo, "specjutsu.toml"),
        first_scenario,
    }
}

#[test]
fn mig_012_existing_config_gets_the_prefix_spliced() {
    let run = existing_config_case("\n[ids.prefixes]\nmath = \"MATH\"\n");
    assert!(
        run.preview
            .contains("change specjutsu.toml (1 ID prefix)\n"),
        "{}",
        run.preview
    );
    assert_eq!(run.status_after_preview, "");
    assert_eq!(
        run.config,
        format!("{CONFIG_HEAD}\n[ids.prefixes]\nmath = \"MATH\"\ndistribution = \"DIST\"\n")
    );
    assert_eq!(
        run.first_scenario,
        "#### Scenario: DIST-001 Adds two numbers"
    );
}

#[test]
fn mig_012_existing_config_without_a_table_gets_one() {
    let run = existing_config_case("");
    assert!(
        run.preview
            .contains("change specjutsu.toml (2 ID prefixes)\n"),
        "{}",
        run.preview
    );
    assert_eq!(run.status_after_preview, "");
    assert_eq!(
        run.config,
        format!("{CONFIG_HEAD}\n[ids.prefixes]\ndistribution = \"DIST\"\nmath = \"MATH\"\n")
    );
    assert_eq!(
        run.first_scenario,
        "#### Scenario: DIST-001 Adds two numbers"
    );
}

/// The context, `-` and `+` lines of `path`'s diff in `sj migrate --diff` output, each
/// without its one-character prefix.
fn diff_lines(out: &str, path: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut lines = out.lines();
    let from = format!("--- a/{path}");
    assert!(
        lines.any(|l| l == from),
        "no diff header for {path} in:\n{out}"
    );
    assert_eq!(
        lines.next(),
        Some(format!("+++ b/{path}").as_str()),
        "{out}"
    );
    let (mut context, mut minus, mut plus) = (Vec::new(), Vec::new(), Vec::new());
    for l in lines.take_while(|l| !l.starts_with("--- a/")) {
        if let Some(rest) = l.strip_prefix(' ') {
            context.push(rest.to_string());
        } else if let Some(rest) = l.strip_prefix('-') {
            minus.push(rest.to_string());
        } else if let Some(rest) = l.strip_prefix('+') {
            plus.push(rest.to_string());
        }
    }
    (context, minus, plus)
}

/// A line that, trimmed, is only JSON punctuation: brackets, braces and commas.
fn is_punctuation(line: &str) -> bool {
    let t = line.trim();
    !t.is_empty() && t.chars().all(|c| "{}[],".contains(c))
}

/// A line of the Superpowers entry: it names `enabledPlugins` or `superpowers`.
fn is_superpowers(line: &str) -> bool {
    line.contains("enabledPlugins") || line.contains("superpowers")
}

/// A line of a specjutsu hook entry: it runs `sj hook`, or opens the added `SessionStart`
/// list that holds one.
fn is_specjutsu_hook(line: &str) -> bool {
    line.contains("sj hook") || line.trim() == "\"SessionStart\": ["
}

/// MIG-013: a `.claude/settings.json` with the Superpowers plugin and one lint hook.
const SUPERPOWERS_LINT_SETTINGS: &str = r#"{
  "enabledPlugins": {
    "superpowers@superpowers-marketplace": true
  },
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "npm run lint"
          }
        ]
      }
    ]
  }
}
"#;

/// MIG-014: a `.claude/settings.json` with one lint hook.
const LINT_HOOK_SETTINGS: &str = r#"{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "npm run lint"
          }
        ]
      }
    ]
  }
}
"#;

/// MIG-018: a gitignored `.claude/settings.json` with one lint hook, on compact lines.
const GITIGNORED_HOOK_SETTINGS: &str = r#"{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [{ "type": "command", "command": "npm run lint" }]
      }
    ]
  }
}
"#;

#[test]
fn mig_013_diff_shows_the_settings_change_and_writes_nothing() {
    let repo = support::Repo::with_lib("");
    repo.write(".claude/settings.json", SUPERPOWERS_LINT_SETTINGS);
    repo.commit("superpowers project");
    let out = migrate(repo.path(), &["--from", "superpowers", "--diff"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    let (context, minus, plus) = diff_lines(&out, ".claude/settings.json");
    for l in &minus {
        assert!(is_superpowers(l) || is_punctuation(l), "- {l}\n{out}");
    }
    for l in &plus {
        assert!(is_specjutsu_hook(l) || is_punctuation(l), "+ {l}\n{out}");
    }
    assert!(
        minus
            .iter()
            .any(|l| l.contains("superpowers@superpowers-marketplace")),
        "{out}"
    );
    assert!(
        plus.iter().any(|l| l.contains("sj hook claude pre-edit")),
        "{out}"
    );
    assert!(
        plus.iter()
            .any(|l| l.contains("sj hook claude session-start")),
        "{out}"
    );
    assert!(
        !minus
            .iter()
            .chain(&plus)
            .any(|l| l.contains("npm run lint")),
        "{out}"
    );
    assert!(
        context
            .iter()
            .any(|l| l.trim() == "\"command\": \"npm run lint\""),
        "{out}"
    );
    assert_eq!(status(&repo), "");
}

#[test]
fn mig_014_preview_says_one_existing_hook_is_kept() {
    let repo = support::Repo::with_lib("");
    repo.write(".claude/settings.json", LINT_HOOK_SETTINGS);
    repo.commit("project with a hook");
    let out = migrate(repo.path(), &["--from", "superpowers"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = out
        .lines()
        .filter(|l| l.contains(".claude/settings.json"))
        .collect();
    assert_eq!(lines.len(), 1, "{out}");
    assert!(
        lines[0].ends_with("(merged: 1 existing hook kept)"),
        "{out}"
    );
}

/// Every file under the repo but `.git/`, with its content, keyed by its relative path.
fn snapshot(repo: &support::Repo) -> std::collections::BTreeMap<String, Vec<u8>> {
    fn walk(dir: &Path, root: &Path, out: &mut std::collections::BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.file_name().is_some_and(|n| n == ".git") {
                continue;
            }
            if p.is_dir() {
                walk(&p, root, out);
            } else {
                let rel = p
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(repo.path(), repo.path(), &mut out);
    out
}

fn undo_manifest(repo: &support::Repo) -> std::path::PathBuf {
    let dir = repo.git(&["rev-parse", "--absolute-git-dir"]);
    Path::new(dir.trim()).join("sj-migrate-undo.json")
}

#[test]
fn mig_017_a_write_ends_with_the_undo_rollback_line() {
    let repo = openspec_repo();
    let out = migrate(repo.path(), &["--from", "openspec", "--write"])
        .assert()
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    assert_eq!(
        out.lines().last(),
        Some("rollback: sj migrate --undo"),
        "{out}"
    );
    assert!(!out.lines().any(|l| l.contains("git clean")), "{out}");
}

#[test]
fn mig_015_undo_restores_migrates_files_and_keeps_new_ones() {
    let repo = openspec_repo();
    let before = snapshot(&repo);
    migrate(repo.path(), &["--from", "openspec", "--write"])
        .assert()
        .success();
    assert_ne!(snapshot(&repo), before);
    assert!(undo_manifest(&repo).is_file());
    repo.write("notes.txt", "my notes\n");

    Command::cargo_bin("sj")
        .unwrap()
        .args(["migrate", "--undo", "--root"])
        .arg(repo.path())
        .assert()
        .success();

    let mut expected = before;
    expected.insert("notes.txt".into(), b"my notes\n".to_vec());
    assert_eq!(snapshot(&repo), expected);
    assert_eq!(status(&repo), "?? notes.txt\n");
    assert!(!undo_manifest(&repo).exists());
}

#[test]
fn mig_016_undo_refuses_when_a_migrated_file_was_edited_since() {
    let repo = openspec_repo();
    // The specs still lack IDs, so the write exits 1 on validate; its files are written.
    let _ = migrate(repo.path(), &["--from", "superpowers", "--write"]).assert();
    let settings = repo.path().join(".claude/settings.json");
    let edited = std::fs::read_to_string(&settings)
        .unwrap()
        .replace('{', "{ ");
    std::fs::write(&settings, edited).unwrap();
    let before = snapshot(&repo);
    let manifest = std::fs::read(undo_manifest(&repo)).unwrap();

    Command::cargo_bin("sj")
        .unwrap()
        .args(["migrate", "--undo", "--root"])
        .arg(repo.path())
        .assert()
        .code(2)
        .stderr(predicate::str::contains(".claude/settings.json"));

    assert_eq!(snapshot(&repo), before);
    assert_eq!(std::fs::read(undo_manifest(&repo)).unwrap(), manifest);
}

#[test]
fn mig_018_undo_restores_a_gitignored_file_migrate_changed() {
    let repo = support::Repo::with_lib("");
    repo.write("openspec/specs/math/spec.md", SPEC);
    repo.write(".gitignore", ".claude/settings.json\n");
    repo.commit("project");
    repo.write(".claude/settings.json", GITIGNORED_HOOK_SETTINGS);
    assert_eq!(status(&repo), "");

    // The specs still lack IDs, so the write may exit 1 on validate; its files are written.
    let _ = migrate(repo.path(), &["--from", "superpowers", "--write"]).assert();
    assert!(read(&repo, ".claude/settings.json").contains("sj hook claude pre-edit"));

    Command::cargo_bin("sj")
        .unwrap()
        .args(["migrate", "--undo", "--root"])
        .arg(repo.path())
        .assert()
        .success();

    let after = std::fs::read(repo.path().join(".claude/settings.json")).unwrap();
    assert_eq!(String::from_utf8(after).unwrap(), GITIGNORED_HOOK_SETTINGS);
}

/// Undo puts back a file's working-tree bytes, smudge and eol conversion included: a file
/// checked out with CRLF endings comes back with CRLF.
#[test]
fn undo_restores_crlf_line_endings() {
    let repo = openspec_repo();
    repo.write(".gitattributes", "openspec/config.yaml text eol=crlf\n");
    let crlf = CONFIG_YAML.replace('\n', "\r\n");
    repo.write("openspec/config.yaml", &crlf);
    repo.commit("crlf config");
    assert_eq!(status(&repo), "");
    migrate(repo.path(), &["--from", "openspec", "--write"])
        .assert()
        .success();
    assert!(!repo.path().join("openspec/config.yaml").exists());

    Command::cargo_bin("sj")
        .unwrap()
        .args(["migrate", "--undo", "--root"])
        .arg(repo.path())
        .assert()
        .success();

    assert_eq!(read(&repo, "openspec/config.yaml"), crlf);
}

/// Through `sj migrate`, a prefix clash that cannot be lengthened away stops the
/// migration before it writes anything.
#[test]
fn migrate_refuses_an_unresolvable_prefix_clash() {
    let repo = openspec_repo();
    repo.write(
        "specjutsu.toml",
        "schema = 1\nspec_root = \"openspec\"\n\n[ids.prefixes]\nbilling = \"BILL\"\n",
    );
    for cap in ["bill", "billing"] {
        repo.write(&format!("openspec/specs/{cap}/spec.md"), SPEC);
    }
    repo.commit("config and clashing capabilities");
    migrate(repo.path(), &["--from", "openspec", "--write"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains(
            "capabilities `bill` and `billing` both use prefix BILL",
        ));
    assert_eq!(status(&repo), "");
}

/// Stdout of `sj migrate` run with `args`, whatever it exits with, after checking that it
/// starts with `first`.
fn migrated(repo: &support::Repo, args: &[&str], first: &str) -> String {
    let out = migrate(repo.path(), args).output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.starts_with(first),
        "{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    stdout
}

/// The `review` lines of `sj migrate` output, sorted.
fn review_lines(out: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = out.lines().filter(|l| l.starts_with("review ")).collect();
    lines.sort_unstable();
    lines
}

/// `count` numbered lines of filler, with the given 1-based lines replaced.
fn numbered_lines(count: usize, replaced: &[(usize, &str)]) -> String {
    (1..=count)
        .map(|n| match replaced.iter().find(|(at, _)| *at == n) {
            Some((_, text)) => format!("{text}\n"),
            None => format!("Line {n}.\n"),
        })
        .collect()
}

#[test]
fn mig_019_files_that_still_name_the_replaced_tools_are_listed() {
    let repo = openspec_repo();
    let agents = numbered_lines(
        20,
        &[
            (12, "Start with `/opsx:propose`."),
            (20, "Use superpowers:test-driven-development."),
        ],
    );
    let ci = numbered_lines(
        8,
        &[
            (1, "on: push"),
            (2, "jobs:"),
            (3, "  spec:"),
            (4, "    runs-on: ubuntu-latest"),
            (5, "    steps:"),
            (6, "      - uses: actions/checkout@v4"),
            (7, "      - uses: actions/setup-node@v4"),
            (8, "      - run: npm install -g @fission-ai/openspec@1.14.0"),
        ],
    );
    repo.write("AGENTS.md", &agents);
    repo.write(".github/workflows/ci.yml", &ci);
    repo.commit("agent rules and CI");

    let out = migrate(
        repo.path(),
        &["--from", "openspec", "--from", "superpowers", "--write"],
    )
    .assert()
    .success()
    .get_output()
    .stdout
    .clone();
    let out = String::from_utf8(out).unwrap();

    assert_eq!(
        review_lines(&out),
        [
            "review .github/workflows/ci.yml:8 (1 line names OpenSpec)",
            "review AGENTS.md:12 (2 lines name OpenSpec or Superpowers)",
            "review docs/superpowers/plans/2026-01-01-plan.md (kept)",
        ],
        "{out}"
    );
    assert_eq!(read(&repo, ".github/workflows/ci.yml"), ci);
    let after = read(&repo, "AGENTS.md");
    let added = after
        .strip_prefix(&agents)
        .unwrap_or_else(|| panic!("AGENTS.md was rewritten:\n{after}"))
        .trim();
    assert!(added.starts_with("<!-- specjutsu:begin -->"), "{after}");
    assert!(added.ends_with("<!-- specjutsu:end -->"), "{after}");
}

/// Writes each text as line 1 of its own file under `notes/`, commits them, runs `sj migrate`
/// with `args` and checks that every file is listed as naming `tool`.
fn assert_each_is_listed(
    repo: &support::Repo,
    texts: &[String],
    args: &[&str],
    first: &str,
    tool: &str,
) {
    for (i, text) in texts.iter().enumerate() {
        repo.write(&format!("notes/{i:02}.md"), &format!("{text}\n"));
    }
    repo.commit("notes");
    let out = migrated(repo, args, first);
    let listed = review_lines(&out);
    let missing: Vec<&str> = texts
        .iter()
        .enumerate()
        .filter(|(i, _)| {
            let line = format!("review notes/{i:02}.md:1 (1 line names {tool})");
            !listed.contains(&line.as_str())
        })
        .map(|(_, text)| text.as_str())
        .collect();
    assert!(missing.is_empty(), "not listed: {missing:#?}\n{out}");
}

/// MIG-019: every OpenSpec command, skill, package and removed folder is looked for.
#[test]
fn mig_019_every_openspec_pattern_is_looked_for() {
    let mut texts: Vec<String> = vec!["Run /opsx:apply.".into(), "npx @fission-ai/openspec".into()];
    for skill in ["explore", "propose", "onboard", "sync-specs"] {
        texts.push(format!("Use the openspec-{skill} skill."));
    }
    for skill in [
        "new",
        "continue",
        "apply",
        "ff",
        "update",
        "verify",
        "archive",
        "bulk-archive",
    ] {
        texts.push(format!("Use the openspec-{skill}-change skill."));
    }
    for command in [
        "init",
        "update",
        "list",
        "view",
        "validate",
        "show",
        "archive",
        "status",
        "instructions",
        "templates",
        "schemas",
        "new",
        "config",
        "completion",
        "feedback",
        "--version",
        "-V",
        "--help",
        "-h",
    ] {
        texts.push(format!("Run `openspec {command}`."));
    }
    assert_each_is_listed(
        &openspec_repo(),
        &texts,
        &["--from", "openspec", "--write"],
        "migrate: wrote openspec\n",
        "OpenSpec",
    );
}

/// MIG-019: every Superpowers skill, plugin and folder reference is looked for.
#[test]
fn mig_019_every_superpowers_pattern_is_looked_for() {
    let texts: Vec<String> = vec![
        "Use superpowers:brainstorming.".into(),
        "Install superpowers@superpowers-marketplace.".into(),
        "Plans live in docs/superpowers.".into(),
    ];
    assert_each_is_listed(
        &openspec_repo(),
        &texts,
        &["--from", "openspec", "--from", "superpowers", "--write"],
        "migrate: wrote openspec, superpowers\n",
        "Superpowers",
    );
}

/// `CONFIG_YAML` with a task rule that names a Superpowers skill.
fn config_naming_superpowers() -> String {
    let task_rule = "    - \"Commit the failing test first\"\n";
    CONFIG_YAML.replace(
        task_rule,
        &format!("{task_rule}    - Follow superpowers:test-driven-development for every task\n"),
    )
}

/// The 1-based number of the first line of `openspec/principles.md` holding `needle`.
fn principles_line(repo: &support::Repo, needle: &str) -> usize {
    let principles = read(repo, "openspec/principles.md");
    1 + principles
        .lines()
        .position(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("{needle} was not moved:\n{principles}"))
}

#[test]
fn mig_020_guidance_files_in_the_spec_root_are_checked() {
    let repo = openspec_repo();
    repo.write("openspec/config.yaml", &config_naming_superpowers());
    repo.write(
        "openspec/AGENTS.md",
        "# OpenSpec Instructions\n\nRun openspec validate --strict\n",
    );
    repo.commit("guidance");

    let out = migrated(
        &repo,
        &["--from", "openspec", "--from", "superpowers", "--write"],
        "migrate: wrote openspec, superpowers\n",
    );

    let line = principles_line(&repo, "superpowers:test-driven-development");
    let named: Vec<&str> = review_lines(&out)
        .into_iter()
        .filter(|l| l.contains("openspec/principles.md"))
        .collect();
    assert_eq!(
        named,
        [format!(
            "review openspec/principles.md:{line} (1 line names Superpowers)"
        )],
        "{out}"
    );
    assert!(
        review_lines(&out).contains(&"review openspec/AGENTS.md:3 (1 line names OpenSpec)"),
        "{out}"
    );
}

#[test]
fn mig_021_spec_paths_specs_and_archived_changes_are_not_leftovers() {
    let repo = openspec_repo();
    repo.write(
        "astro.config.ts",
        "export default { specs: \"../../openspec/specs\" };\n",
    );
    repo.write(
        "openspec/changes/archive/2026-01-01-add/tasks.md",
        "## 1. Add\n\n- [x] 1.1 Run `/opsx:apply`\n",
    );
    repo.write(
        "openspec/specs/math/spec.md",
        &SPEC.replace("Math.\n", "Math, built with `/opsx:apply`.\n"),
    );
    repo.commit("paths and history");

    let out = migrated(
        &repo,
        &["--from", "openspec", "--write"],
        "migrate: wrote openspec\n",
    );

    for path in [
        "astro.config.ts",
        "openspec/changes/archive/2026-01-01-add/tasks.md",
        "openspec/specs/math/spec.md",
    ] {
        assert!(
            !review_lines(&out).iter().any(|l| l.contains(path)),
            "{path}\n{out}"
        );
    }
}

/// MIG-021: a project's own names, product names in prose and ignored files aren't
/// leftovers, and a `docs/superpowers/` file is listed only as kept.
#[test]
fn mig_021_own_names_prose_and_ignored_files_are_not_leftovers() {
    let repo = openspec_repo();
    repo.write(
        "NOTES.md",
        "We moved from OpenSpec to specjutsu.\n\
         Superpowers is an ordinary word, and so are superpowers.\n\
         An openspec change, an openspec spec and an openspec schema.\n\
         Our openspec-notes skill stays.\n",
    );
    repo.write(
        "docs/superpowers/plans/2026-01-01-plan.md",
        "# Plan\n\nUse superpowers:executing-plans.\n",
    );
    repo.write(".gitignore", "target/\nCargo.lock\nlocal/\n");
    repo.commit("notes");
    repo.write("local/old.md", "/opsx:apply\nsuperpowers:brainstorming\n");

    let out = migrated(
        &repo,
        &["--from", "openspec", "--from", "superpowers", "--write"],
        "migrate: wrote openspec, superpowers\n",
    );

    assert_eq!(
        review_lines(&out),
        ["review docs/superpowers/plans/2026-01-01-plan.md (kept)"],
        "{out}"
    );
}

/// MIG-021: the Spec Kit product names, a project's own `speckit-` name and ignored files
/// aren't leftovers.
#[test]
fn mig_021_spec_kit_names_in_prose_and_ignored_files_are_not_leftovers() {
    let repo = speckit_repo();
    repo.write(
        "CONTRIBUTING.md",
        "We planned with Spec Kit, also written spec-kit.\nOur speckit-notes skill stays.\n",
    );
    repo.write(".gitignore", "target/\nCargo.lock\nlocal/\n");
    repo.commit("notes");
    repo.write("local/old.md", "/speckit.plan\n");

    let out = migrated(
        &repo,
        &["--from", "speckit", "--write"],
        "migrate: wrote speckit\n",
    );

    for path in ["CONTRIBUTING.md", "local/old.md"] {
        assert!(
            !review_lines(&out).iter().any(|l| l.contains(path)),
            "{path}\n{out}"
        );
    }
}

/// MIG-021: a project's own path that only starts like `docs/superpowers` isn't a leftover.
#[test]
fn mig_021_a_project_path_starting_like_docs_superpowers_is_not_a_leftover() {
    let repo = openspec_repo();
    repo.write("docs/superpowers-notes.md", "# Notes\n");
    repo.write("CONTRIBUTING.md", "Read docs/superpowers-notes.md first.\n");
    repo.commit("own notes");

    let out = migrated(
        &repo,
        &["--from", "superpowers", "--write"],
        "migrate: wrote superpowers\n",
    );

    assert_eq!(
        review_lines(&out),
        ["review docs/superpowers/plans/2026-01-01-plan.md (kept)"],
        "{out}"
    );
}

/// MIG-021: a file that isn't UTF-8 and, on Unix, a symbolic link aren't listed.
#[test]
fn mig_021_files_that_are_not_utf_8_and_symbolic_links_are_not_leftovers() {
    let repo = openspec_repo();
    repo.write(".gitignore", "target/\nCargo.lock\nlocal/\n");
    repo.write("local/old.md", "/opsx:apply\n");
    std::fs::create_dir_all(repo.path().join("notes")).unwrap();
    std::fs::write(
        repo.path().join("notes/latin1.md"),
        b"Run /opsx:apply, caf\xe9.\n",
    )
    .unwrap();
    // Only following the link would reach the ignored file it points to.
    #[cfg(unix)]
    std::os::unix::fs::symlink("../local/old.md", repo.path().join("notes/linked.md")).unwrap();
    repo.commit("bytes and a link");

    let out = migrated(
        &repo,
        &["--from", "openspec", "--write"],
        "migrate: wrote openspec\n",
    );

    for path in ["notes/latin1.md", "notes/linked.md"] {
        assert!(
            !review_lines(&out).iter().any(|l| l.contains(path)),
            "{path}\n{out}"
        );
    }
}

/// MIG-021: an ignored `principles.md` the import would write isn't listed, in the preview
/// or after the write.
#[test]
fn mig_021_an_ignored_principles_file_is_not_a_leftover() {
    let repo = openspec_repo();
    repo.write(
        ".gitignore",
        "target/\nCargo.lock\nopenspec/principles.md\n",
    );
    repo.write("openspec/config.yaml", &config_naming_superpowers());
    repo.commit("ignored principles");

    let preview = previewed(
        &repo,
        &["--from", "openspec", "--from", "superpowers"],
        "migrate: openspec, superpowers (dry run; --write applies it)\n",
    );
    let written = migrated(
        &repo,
        &["--from", "openspec", "--from", "superpowers", "--write"],
        "migrate: wrote openspec, superpowers\n",
    );

    // The rule was moved into the ignored file, so there was a line to list.
    principles_line(&repo, "superpowers:test-driven-development");
    for out in [&preview, &written] {
        assert!(
            !review_lines(out)
                .iter()
                .any(|l| l.contains("openspec/principles.md")),
            "{out}"
        );
    }
}

/// Stdout of a preview run with `args`, after checking that it exits 0, starts with `first`
/// and leaves the tree clean.
fn previewed(repo: &support::Repo, args: &[&str], first: &str) -> String {
    let out = migrate(repo.path(), args)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    assert!(out.starts_with(first), "{out}");
    assert_eq!(status(repo), "", "{out}");
    out
}

/// The `review` lines that aren't `(kept)`, in the order they are printed.
fn leftover_lines(out: &str) -> Vec<&str> {
    out.lines()
        .filter(|l| l.starts_with("review ") && !l.ends_with("(kept)"))
        .collect()
}

/// An `AGENTS.md` whose line 12 names an OpenSpec command.
fn agents_naming_opsx() -> String {
    numbered_lines(12, &[(12, "Start with `/opsx:propose`.")])
}

#[test]
fn mig_024_the_preview_lists_the_same_files_as_the_write() {
    let repo = openspec_repo();
    repo.write("AGENTS.md", &agents_naming_opsx());
    repo.write("openspec/config.yaml", &config_naming_superpowers());
    repo.commit("agent rules");

    let preview = previewed(
        &repo,
        &["--from", "openspec", "--from", "superpowers"],
        "migrate: openspec, superpowers (dry run; --write applies it)\n",
    );
    let written = migrated(
        &repo,
        &["--from", "openspec", "--from", "superpowers", "--write"],
        "migrate: wrote openspec, superpowers\n",
    );

    let line = principles_line(&repo, "superpowers:test-driven-development");
    let expected = [
        "review AGENTS.md:12 (1 line names OpenSpec)".to_string(),
        format!("review openspec/principles.md:{line} (1 line names Superpowers)"),
    ];
    assert_eq!(leftover_lines(&preview), expected, "{preview}");
    assert_eq!(leftover_lines(&written), expected, "{written}");
    assert_eq!(review_lines(&preview), review_lines(&written));
    assert!(
        !review_lines(&preview)
            .iter()
            .any(|l| l.contains("openspec-propose")),
        "{preview}"
    );
}

/// MIG-024: the constitution is read as the `principles.md` the import would write.
#[test]
fn mig_024_the_preview_lists_the_principles_a_spec_kit_import_would_write() {
    let repo = speckit_repo();
    let path = ".specify/memory/constitution.md";
    let constitution = read(&repo, path);
    repo.write(
        path,
        &format!("{constitution}\nPlan every feature with `/speckit.plan`.\n"),
    );
    repo.commit("constitution naming a command");

    let preview = previewed(
        &repo,
        &["--from", "speckit"],
        "migrate: speckit (dry run; --write applies it)\n",
    );
    let written = migrated(
        &repo,
        &["--from", "speckit", "--write"],
        "migrate: wrote speckit\n",
    );

    let line = principles_line(&repo, "/speckit.plan");
    let expected = [format!(
        "review openspec/principles.md:{line} (1 line names Spec Kit)"
    )];
    assert_eq!(leftover_lines(&preview), expected, "{preview}");
    assert_eq!(leftover_lines(&written), expected, "{written}");
}

/// MIG-024: with `--diff` the `review` lines come before the diff.
#[test]
fn mig_024_the_preview_prints_the_review_lines_before_the_diff() {
    let repo = openspec_repo();
    repo.write("AGENTS.md", &agents_naming_opsx());
    repo.commit("agent rules");

    let out = previewed(
        &repo,
        &["--from", "openspec", "--from", "superpowers", "--diff"],
        "migrate: openspec, superpowers (dry run; --write applies it)\n",
    );

    let (before, diff) = out
        .split_once("\n--- a/")
        .unwrap_or_else(|| panic!("no diff:\n{out}"));
    assert_eq!(
        leftover_lines(before),
        ["review AGENTS.md:12 (1 line names OpenSpec)"],
        "{out}"
    );
    assert_eq!(leftover_lines(diff), Vec::<&str>::new(), "{out}");
}

/// MIG-024: a project folder that isn't a git work tree gets the same preview lines, and
/// files `.gitignore` excludes still aren't listed.
#[test]
fn mig_024_the_preview_outside_a_git_work_tree_lists_the_same_files() {
    let repo = openspec_repo();
    repo.write("AGENTS.md", &agents_naming_opsx());
    repo.write("openspec/config.yaml", &config_naming_superpowers());
    repo.write(".gitignore", "target/\nCargo.lock\nlocal/\n");
    repo.write("local/old.md", "/opsx:apply\n");
    let plain = support::Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    copy(repo.path(), plain.path());
    assert!(!plain.path().join(".git").exists());

    let out = migrate(
        plain.path(),
        &["--from", "openspec", "--from", "superpowers"],
    )
    .assert()
    .success()
    .get_output()
    .stdout
    .clone();
    let preview = String::from_utf8(out).unwrap();

    // Only a git work tree can be written, so the line number comes from writing the original.
    repo.commit("agent rules");
    migrated(
        &repo,
        &["--from", "openspec", "--from", "superpowers", "--write"],
        "migrate: wrote openspec, superpowers\n",
    );
    let line = principles_line(&repo, "superpowers:test-driven-development");
    assert_eq!(
        leftover_lines(&preview),
        [
            "review AGENTS.md:12 (1 line names OpenSpec)".to_string(),
            format!("review openspec/principles.md:{line} (1 line names Superpowers)"),
        ],
        "{preview}"
    );
}

#[test]
fn mig_025_only_the_tools_being_replaced_are_looked_for() {
    let repo = speckit_repo();
    repo.write(
        "CONTRIBUTING.md",
        &numbered_lines(
            6,
            &[
                (4, "Plan with `/speckit.plan`."),
                (6, "Brainstorm with superpowers:brainstorming."),
            ],
        ),
    );
    repo.commit("contributing guide");

    let out = migrated(
        &repo,
        &["--from", "speckit", "--write"],
        "migrate: wrote speckit\n",
    );

    let named: Vec<&str> = review_lines(&out)
        .into_iter()
        .filter(|l| l.contains("CONTRIBUTING.md"))
        .collect();
    assert_eq!(
        named,
        ["review CONTRIBUTING.md:4 (1 line names Spec Kit)"],
        "{out}"
    );
}

/// MIG-025: every Spec Kit command, skill, package and removed folder is looked for.
#[test]
fn mig_025_every_spec_kit_pattern_is_looked_for() {
    let mut texts: Vec<String> = vec![
        "Run /speckit to start.".into(),
        "The templates are in .specify/templates.".into(),
        "Run `specify init`.".into(),
        "Run `specify check`.".into(),
        "uv tool install specify-cli".into(),
        "See github/spec-kit.".into(),
    ];
    for name in [
        "constitution",
        "specify",
        "clarify",
        "plan",
        "tasks",
        "analyze",
        "implement",
        "checklist",
        "taskstoissues",
        "git-commit",
    ] {
        texts.push(format!("Use the speckit-{name} skill."));
        texts.push(format!("Run speckit.{name}."));
    }
    assert_each_is_listed(
        &speckit_repo(),
        &texts,
        &["--from", "speckit", "--write"],
        "migrate: wrote speckit\n",
        "Spec Kit",
    );
}

/// A spec with `count` scenarios, numbered `MATH-001` onwards when `ids` is set and without
/// IDs otherwise, which the migration then assigns.
fn spec_with(count: usize, ids: bool) -> String {
    let mut spec = "# math Specification\n\n## Purpose\nMath.\n\n## Requirements\n\n\
                    ### Requirement: Add\nThe system SHALL add.\n"
        .to_string();
    for n in 1..=count {
        let id = if ids {
            format!("MATH-{n:03} ")
        } else {
            String::new()
        };
        spec.push_str(&format!(
            "\n#### Scenario: {id}Adds {n}\n- **WHEN** {n} is added to 0\n- **THEN** the result is {n}\n"
        ));
    }
    spec
}

/// A Cargo project using OpenSpec with one spec, not yet committed.
fn math_repo(spec: &str) -> support::Repo {
    let repo = support::Repo::with_lib("");
    repo.write("openspec/specs/math/spec.md", spec);
    repo.write("openspec/changes/.gitkeep", "");
    repo
}

/// Stdout of `sj migrate --from openspec --write`, after checking that it exits 0.
fn written_openspec(repo: &support::Repo) -> String {
    let out = migrate(repo.path(), &["--from", "openspec", "--write"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(out).unwrap()
}

fn last_two_lines(out: &str) -> Vec<&str> {
    let lines: Vec<&str> = out.lines().collect();
    lines[lines.len().saturating_sub(2)..].to_vec()
}

#[test]
fn mig_022_a_project_with_untested_scenarios_is_told_about_the_baseline() {
    let repo = math_repo(&spec_with(40, false));
    repo.commit("40 untested scenarios");

    let out = written_openspec(&repo);

    assert_eq!(
        last_two_lines(&out),
        [
            "next: 40 scenarios have no test; commit the migration, then run sj trace --write-baseline",
            "rollback: sj migrate --undo",
        ],
        "{out}"
    );
}

#[test]
fn mig_022_one_untested_scenario_is_counted_in_the_singular() {
    let repo = math_repo(&spec_with(1, false));
    repo.commit("one untested scenario");

    let out = written_openspec(&repo);

    assert_eq!(
        last_two_lines(&out),
        [
            "next: 1 scenario has no test; commit the migration, then run sj trace --write-baseline",
            "rollback: sj migrate --undo",
        ],
        "{out}"
    );
}

/// MIG-022: of five scenarios, one has a test and the baseline lists two, so two are counted.
#[test]
fn mig_022_gaps_the_baseline_lists_are_not_counted() {
    let repo = math_repo(&spec_with(5, true));
    repo.write("tests/math.rs", "#[test]\nfn math_001_adds_1() {}\n");
    repo.write(
        "openspec/trace-baseline.txt",
        "gap MATH-002\ngap MATH-003\n",
    );
    repo.commit("partly accepted gaps");

    let out = written_openspec(&repo);

    assert_eq!(
        last_two_lines(&out),
        [
            "next: 2 scenarios have no test; commit the migration, then run sj trace --write-baseline",
            "rollback: sj migrate --undo",
        ],
        "{out}"
    );
}

#[test]
fn mig_023_a_project_with_no_new_gaps_gets_no_baseline_line() {
    let repo = math_repo(&spec_with(2, true));
    repo.write("tests/math.rs", "#[test]\nfn math_001_adds_1() {}\n");
    repo.write("openspec/trace-baseline.txt", "gap MATH-002\n");
    repo.commit("one tested and one accepted scenario");

    let out = written_openspec(&repo);

    assert!(
        !out.lines().any(|l| l.contains("--write-baseline")),
        "{out}"
    );
    assert_eq!(
        out.lines().last(),
        Some("rollback: sj migrate --undo"),
        "{out}"
    );
}

/// MIG-023: only a write points to the baseline, so the preview never does, even with
/// untested scenarios.
#[test]
fn mig_023_the_preview_never_prints_the_baseline_line() {
    let repo = math_repo(&spec_with(2, true));
    repo.commit("two untested scenarios");

    let out = previewed(
        &repo,
        &["--from", "openspec"],
        "migrate: openspec (dry run; --write applies it)\n",
    );

    assert!(
        !out.lines().any(|l| l.contains("--write-baseline")),
        "{out}"
    );
}

/// A pnpm and vitest OpenSpec project without a `specjutsu.toml`, committed, with things
/// `sj adopt` notes: a vitest `include` taken from a variable, a second vitest config and a
/// package with no runner.
fn noted_repo() -> support::Repo {
    let repo = support::Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write("package.json", r#"{"name":"root","private":true}"#);
    repo.write("pnpm-workspace.yaml", "packages:\n  - apps/*\n");
    repo.write("pnpm-lock.yaml", "lockfileVersion: '9.0'\n");
    repo.write(
        "apps/api/package.json",
        r#"{"name":"api","devDependencies":{"vitest":"^3.0.0"}}"#,
    );
    repo.write(
        "apps/api/vitest.config.ts",
        "const tests = [\"src/**/*.test.ts\"];\nexport default { test: { include: tests } };\n",
    );
    repo.write("apps/api/vitest.deployed.config.ts", "export default {};\n");
    repo.write("apps/web/package.json", r#"{"name":"web"}"#);
    repo.write("openspec/specs/math/spec.md", SPEC);
    repo.write("openspec/changes/.gitkeep", "");
    repo.commit("openspec project");
    repo
}

/// What `sj adopt --dry-run` prints for `repo`: the config on stdout and the notes on stderr.
fn adopt_dry_run(repo: &support::Repo) -> (String, String) {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["adopt", "--dry-run", "--root"])
        .arg(repo.path())
        .assert()
        .success()
        .get_output()
        .clone();
    (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// The stdout and stderr of `sj migrate --from openspec` run as a preview, with `--diff` and
/// with `--write`, in that order, after checking each run's exit code and first line. The
/// write exits 1: `sj doctor` reports what [`noted_repo`] is missing.
fn migrate_every_way(repo: &support::Repo) -> [(&'static str, String, String); 3] {
    const PREVIEW: &str = "migrate: openspec (dry run; --write applies it)\n";
    [
        ("", 0, PREVIEW),
        ("--diff", 0, PREVIEW),
        ("--write", 1, "migrate: wrote openspec\n"),
    ]
    .map(|(flag, code, first)| {
        let mut args = vec!["--from", "openspec"];
        args.extend(Some(flag).filter(|f| !f.is_empty()));
        let out = migrate(repo.path(), &args)
            .assert()
            .code(code)
            .get_output()
            .clone();
        let stdout = String::from_utf8(out.stdout).unwrap();
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(stdout.starts_with(first), "{flag}: {stdout}\n{stderr}");
        // `--diff` plans the migration a second time.
        if flag == "--diff" {
            assert!(stdout.contains("\n--- a/"), "{stdout}");
        }
        (flag, stdout, stderr)
    })
}

/// The `note` lines of `text`, in the order they are printed.
fn note_lines(text: &str) -> Vec<&str> {
    text.lines().filter(|l| l.starts_with("note ")).collect()
}

/// MIG-027 (specjutsu/changes/migrate-keeps-adopt-notes).
#[test]
fn mig_027_a_project_with_a_config_gets_no_adopt_notes() {
    let repo = noted_repo();
    let (config, _) = adopt_dry_run(&repo);
    repo.write("specjutsu.toml", &config);
    repo.commit("config");

    for (flag, stdout, stderr) in migrate_every_way(&repo) {
        assert_eq!(note_lines(&stdout), Vec::<&str>::new(), "{flag}: {stdout}");
        assert_eq!(note_lines(&stderr), Vec::<&str>::new(), "{flag}: {stderr}");
    }
}

/// MIG-026 (specjutsu/changes/migrate-keeps-adopt-notes).
#[test]
fn mig_026_a_migration_that_creates_the_config_prints_adopts_notes() {
    let repo = noted_repo();
    let (_, adopt) = adopt_dry_run(&repo);
    let expected = note_lines(&adopt);
    for note in [
        "note    vitest: could not use include from apps/api/vitest.config.ts; check the tests of apps/api:vitest",
        "note    vitest: apps/api/vitest.deployed.config.ts is not a suite; add one by hand if its tests prove scenarios",
        "note    no runner detected: apps/web",
    ] {
        assert_eq!(expected.iter().filter(|l| **l == note).count(), 1, "{adopt}");
    }

    for (flag, stdout, stderr) in migrate_every_way(&repo) {
        assert_eq!(note_lines(&stderr), expected, "{flag}: {stderr}");
        assert_eq!(note_lines(&stdout), Vec::<&str>::new(), "{flag}: {stdout}");
    }
}

/// [`speckit_repo`] with `specs/001-chrome-ai-agent/` moved into `folder`, and `ignore` added
/// to `.gitignore`, committed.
fn speckit_repo_with_feature_in(folder: &str, ignore: &str) -> support::Repo {
    let repo = speckit_repo();
    let to = repo.path().join(folder);
    std::fs::create_dir_all(&to).unwrap();
    std::fs::rename(
        repo.path().join("specs/001-chrome-ai-agent"),
        to.join("001-chrome-ai-agent"),
    )
    .unwrap();
    repo.write(".gitignore", &format!("target/\nCargo.lock\n{ignore}"));
    repo.commit("features moved");
    repo
}

/// The files of a [`snapshot`] below `folder`.
fn under(
    files: &std::collections::BTreeMap<String, Vec<u8>>,
    folder: &str,
) -> std::collections::BTreeMap<String, Vec<u8>> {
    let prefix = format!("{folder}/");
    files
        .iter()
        .filter(|(path, _)| path.starts_with(&prefix))
        .map(|(path, bytes)| (path.clone(), bytes.clone()))
        .collect()
}

#[test]
fn imp_014_migrate_removes_only_what_it_imported_from_the_chosen_folder() {
    let repo = speckit_repo_with_feature_in("docs/specs", "docs/\n");
    repo.write("docs/specs/README.md", "# Specs\n");
    assert_eq!(status(&repo), "");
    let before = snapshot(&repo);
    let chosen = under(&before, "docs/specs/001-chrome-ai-agent");
    let other = under(&before, "specs/002-history");
    assert!(!chosen.is_empty() && !other.is_empty());

    let specs = repo.path().join("docs/specs");
    let out = migrated(
        &repo,
        &[
            "--from",
            "speckit",
            "--specs",
            specs.to_str().unwrap(),
            "--write",
        ],
        "migrate: wrote speckit\n",
    );
    for line in [
        "import docs/specs/001-chrome-ai-agent → 001-chrome-ai-agent (finished, 6 requirements, 5 scenarios, 3 gaps)",
        "remove docs/specs/001-chrome-ai-agent/",
    ] {
        assert!(out.lines().any(|l| l == line), "{line}\n{out}");
    }
    assert!(!out.contains("002-history"), "{out}");
    let root = repo.path();
    assert!(root
        .join("openspec/specs/001-chrome-ai-agent/spec.md")
        .is_file());
    assert!(!root.join(".specify").exists());
    assert!(!root.join("docs/specs/001-chrome-ai-agent").exists());
    assert_eq!(read(&repo, "docs/specs/README.md"), "# Specs\n");
    assert_eq!(under(&snapshot(&repo), "specs/002-history"), other);

    migrate(repo.path(), &["--undo"]).assert().success();
    assert_eq!(
        under(&snapshot(&repo), "docs/specs/001-chrome-ai-agent"),
        chosen
    );
}

/// Run `sj migrate` with `args`, which it must refuse with exit 2. Returns stderr without its
/// backticks.
fn refusal(root: &Path, args: &[&str]) -> String {
    let out = migrate(root, args)
        .assert()
        .code(2)
        .get_output()
        .stderr
        .clone();
    String::from_utf8(out).unwrap().replace('`', "")
}

#[test]
fn imp_015_migrate_refuses_a_chosen_folder_it_cannot_use() {
    // `around` holds the project and, beside it, `shared/`.
    let around = support::Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    let repo = support::Repo::with_lib_in(around.path(), "");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../sj-core/tests/fixtures/speckit");
    copy(&fixture, repo.path());
    for feature in [
        repo.path().join("docs/specs/001-chrome-ai-agent"),
        around.path().join("shared/001-chrome-ai-agent"),
    ] {
        std::fs::create_dir_all(&feature).unwrap();
        copy(&fixture.join("specs/001-chrome-ai-agent"), &feature);
    }
    // `docs` holds no feature: a numbered folder without a spec, and one a level too deep.
    repo.write("docs/001-notes/plan.md", "# Plan\n");
    #[cfg(unix)]
    std::os::unix::fs::symlink("../shared", repo.path().join("linked-specs")).unwrap();
    repo.commit("spec kit project");
    let before = snapshot(&around);

    for folder in [
        "docs/spec",
        "docs",
        "../shared",
        #[cfg(unix)]
        "linked-specs",
    ] {
        let err = refusal(
            repo.path(),
            &["--from", "speckit", "--specs", folder, "--write"],
        );
        assert!(
            err.contains(folder) && !err.contains("unexpected argument"),
            "{folder}: {err}"
        );
        assert_eq!(snapshot(&around), before, "{folder}");
        assert_eq!(status(&repo), "", "{folder}");
    }

    let openspec: &[&str] = &["--from", "openspec", "--specs", "docs/specs", "--write"];
    let undo: &[&str] = &["--undo", "--specs", "docs/specs"];
    for args in [openspec, undo] {
        let err = refusal(repo.path(), args);
        assert!(
            err.contains("--specs needs --from speckit"),
            "{args:?}: {err}"
        );
        assert_eq!(snapshot(&around), before, "{args:?}");
        assert_eq!(status(&repo), "", "{args:?}");
    }

    // With a migration to undo, the refused `--undo` leaves it in place.
    migrated(
        &repo,
        &["--from", "speckit", "--write"],
        "migrate: wrote speckit\n",
    );
    let written = snapshot(&around);
    let err = refusal(repo.path(), undo);
    assert!(err.contains("--specs needs --from speckit"), "{err}");
    assert_eq!(snapshot(&around), written);
}

#[test]
fn imp_016_migrate_imports_features_kept_inside_specify() {
    let repo = speckit_repo_with_feature_in(".specify/specs", "");
    let out = migrated(
        &repo,
        &["--from", "speckit", "--specs", ".specify/specs", "--write"],
        "migrate: wrote speckit\n",
    );
    assert!(repo
        .path()
        .join("openspec/specs/001-chrome-ai-agent/spec.md")
        .is_file());
    assert!(out.lines().any(|l| l == "remove .specify/"), "{out}");
    assert!(
        !out.lines()
            .any(|l| l == "remove .specify/specs/001-chrome-ai-agent/"),
        "{out}"
    );
    assert_eq!(
        out.lines().last(),
        Some("rollback: sj migrate --undo"),
        "{out}"
    );
}

#[test]
fn imp_017_the_diff_preview_reads_an_ignored_chosen_folder() {
    let repo = speckit_repo_with_feature_in("docs/specs", "docs/\n");
    assert_eq!(status(&repo), "");
    let before = snapshot(&repo);
    let out = migrate(
        repo.path(),
        &["--from", "speckit", "--specs", "docs/specs", "--diff"],
    )
    .assert()
    .success()
    .get_output()
    .stdout
    .clone();
    let out = String::from_utf8(out).unwrap();
    let (_, minus, plus) = diff_lines(&out, "openspec/specs/001-chrome-ai-agent/spec.md");
    assert!(minus.is_empty(), "{out}");
    assert!(
        plus.iter()
            .any(|l| l == "# 001-chrome-ai-agent Specification"),
        "{out}"
    );
    assert_eq!(snapshot(&repo), before);
    assert_eq!(status(&repo), "");
}

/// A Spec Kit `spec.md` holding every kind of text the conversion drops. `then` ends the first
/// acceptance item, whose clauses the conversion keeps.
fn lossy_spec(feature: &str, then: &str) -> String {
    format!(
        "# Feature Specification: {feature}

**Created**: 2026-09-27

## User Scenarios & Testing *(mandatory)*

The stories were agreed in the March review.

### User Story 1 - Return to past tasks (Priority: P2)

A sidebar lists past tasks.

**Acceptance Scenarios**:

1. **Given** completed tasks, **When** the sidebar opens, **Then** {then}
2. Starting from an empty profile, **Given** no completed tasks,
   **When** the sidebar opens, **Then** it says that there are none.
3. The list keeps its scroll position.

Note: times are shown in the local time zone.

---

## Requirements *(mandatory)*

The legal team reviewed these requirements.

### Functional Requirements

- **FR-001**: The sidebar MUST list tasks newest first.
"
    )
}

#[test]
fn imp_023_text_the_conversion_drops_survives_in_a_copy_of_spec_md() {
    let repo = speckit_repo();
    // The finished feature's spec as a Windows editor saves it: a BOM and CRLF line endings.
    let finished = format!(
        "\u{feff}{}",
        lossy_spec("Browser Agent", "they appear newest first.").replace('\n', "\r\n")
    );
    let open = lossy_spec(
        "Task History",
        "they appear newest first [NEEDS CLARIFICATION: newest by start or by finish?]",
    );
    let features = [
        (
            "specs/001-chrome-ai-agent",
            finished,
            "openspec/changes/archive/2026-09-27-001-chrome-ai-agent",
        ),
        ("specs/002-history", open, "openspec/changes/002-history"),
    ];
    for (folder, spec, _) in &features {
        repo.write(&format!("{folder}/spec.md"), spec);
    }
    repo.commit("specs with text the conversion drops");
    let root = repo.path();

    migrate(root, &["--from", "speckit", "--write"])
        .assert()
        .stdout(predicate::str::starts_with("migrate: wrote speckit\n"));

    for (folder, _, _) in &features {
        assert!(!root.join(folder).exists(), "{folder}");
    }

    // The marker of the acceptance item is listed once, for the delta spec and not for the copy.
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["spec", "check", "002-history", "--root"])
        .arg(root)
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    let listed: Vec<&str> = out
        .lines()
        .filter(|l| l.contains("newest by start or by finish?"))
        .collect();
    assert_eq!(listed.len(), 1, "{out}");
    assert!(
        listed[0].starts_with("clarify newest by start or by finish? (specs/002-history/spec.md:"),
        "{out}"
    );

    for (folder, spec, change) in &features {
        let copy = format!("{change}/speckit-spec.txt");
        let bytes = std::fs::read(root.join(&copy))
            .unwrap_or_else(|e| panic!("{copy}, the copy of {folder}/spec.md: {e}"));
        assert_eq!(bytes, spec.as_bytes(), "{copy}");
    }
}

#[test]
fn imp_025_a_source_file_that_would_overwrite_the_copy_stops_the_import() {
    let repo = support::Repo::with_lib("");
    repo.write(
        "specs/001-portal/spec.md",
        "# Feature Specification: Portal\n\n## Requirements\n\n### Functional Requirements\n\n\
         - **FR-001**: The system MUST show the portal.\n",
    );
    repo.write("specs/001-portal/SPECKIT-SPEC.txt", "my own notes\n");
    repo.commit("spec kit feature with its own SPECKIT-SPEC.txt");

    let err = refusal(repo.path(), &["--from", "speckit", "--write"]);

    assert!(
        err.contains("specs/001-portal/SPECKIT-SPEC.txt"),
        "stderr does not name the source file: {err}"
    );
    assert_eq!(status(&repo), "");
}

/// A repo with the finished Spec Kit feature `specs/001-portal/`, holding `spec.md` and
/// `files`, committed.
fn portal_repo(files: &[(&str, &str)]) -> support::Repo {
    let repo = support::Repo::with_lib("");
    repo.write(
        "specs/001-portal/spec.md",
        "# Feature Specification: Portal\n\n**Created**: 2026-09-27\n\n## Requirements\n\n\
         ### Functional Requirements\n\n- **FR-001**: The system MUST show the portal.\n",
    );
    for (file, text) in files {
        repo.write(&format!("specs/001-portal/{file}"), text);
    }
    repo.commit("spec kit feature");
    repo
}

#[test]
fn imp_026_a_source_file_in_the_way_of_another_output_stops_the_import() {
    // An open task makes the feature unfinished, so the import writes `specs/001-portal/spec.md`.
    let open = ("tasks.md", "- [ ] T001 Show the portal\n");
    let design: &[(&str, &str)] = &[("plan.md", "# Plan\n"), ("Design.md", "# My design\n")];
    let cases: [(&[(&str, &str)], &str); 4] = [
        (design, "specs/001-portal/Design.md"),
        (
            &[("proposal.md", "# My proposal\n")],
            "specs/001-portal/proposal.md",
        ),
        (
            &[("specs/001-portal/spec.md", "# My spec\n"), open],
            "specs/001-portal/specs/001-portal/spec.md",
        ),
        (&[("specs", "my notes\n"), open], "specs/001-portal/specs"),
    ];
    for (files, taken) in cases {
        let repo = portal_repo(files);
        let err = refusal(repo.path(), &["--from", "speckit", "--write"]);
        assert!(
            err.contains(taken) && !err.contains(&format!("{taken}/")),
            "stderr does not name {taken}: {err}"
        );
        assert_eq!(status(&repo), "", "{taken}");
    }

    let repo = portal_repo(design);
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["import", "speckit", "--write", "--force", "--root"])
        .arg(repo.path())
        .assert()
        .code(2)
        .get_output()
        .stderr
        .clone();
    let err = String::from_utf8(out).unwrap().replace('`', "");
    assert!(
        err.contains("specs/001-portal/Design.md"),
        "stderr does not name the source file: {err}"
    );
    assert_eq!(status(&repo), "");

    // Without `plan.md`, and with the feature finished, neither file is in the way.
    let kept = [
        ("design.md", "# My design\r\n"),
        ("specs/001-portal/spec.md", "# My own spec\n"),
    ];
    let repo = portal_repo(&kept);
    migrate(repo.path(), &["--from", "speckit", "--write"])
        .assert()
        .stdout(predicate::str::starts_with("migrate: wrote speckit\n"));
    for (file, text) in kept {
        let archived = format!("openspec/changes/archive/2026-09-27-001-portal/{file}");
        let bytes = std::fs::read(repo.path().join(&archived))
            .unwrap_or_else(|e| panic!("{archived}: {e}"));
        assert_eq!(bytes, text.as_bytes(), "{archived}");
    }
}

/// A Spec Kit feature for [`features_repo`]: its folder in `specs/`, its `**Created**` date and
/// whether a task is still open.
type FeatureDir<'a> = (&'a str, &'a str, bool);

/// The `spec.md` of the feature in `folder`, different for every folder.
fn feature_spec(folder: &str, created: &str) -> String {
    format!(
        "# Feature Specification: {folder}\n\n**Created**: {created}\n\n\
         ## User Scenarios & Testing\n\n### User Story 1 - See it (Priority: P1)\n\n\
         A broker sees {folder}.\n\n**Acceptance Scenarios**:\n\n\
         1. **Given** a broker, **When** they open {folder}, **Then** it appears (FR-001).\n\n\
         ## Requirements\n\n### Functional Requirements\n\n\
         - **FR-001**: The system MUST show {folder}.\n"
    )
}

/// A repo with these Spec Kit features, committed.
fn features_repo(features: &[FeatureDir]) -> support::Repo {
    let repo = support::Repo::with_lib("");
    for (folder, created, open) in features {
        repo.write(
            &format!("specs/{folder}/spec.md"),
            &feature_spec(folder, created),
        );
        if *open {
            repo.write(
                &format!("specs/{folder}/tasks.md"),
                "- [ ] T001 Show the portal\n",
            );
        }
    }
    repo.commit("spec kit features");
    repo
}

/// The scenario IDs the `spec.md` files at `paths` define, sorted.
fn scenario_ids(repo: &support::Repo, paths: &[&str]) -> Vec<String> {
    let mut ids: Vec<String> = paths
        .iter()
        .flat_map(|path| {
            read(repo, path)
                .lines()
                .filter_map(|l| l.strip_prefix("#### Scenario: "))
                .filter_map(|l| l.split(' ').next().map(str::to_string))
                .collect::<Vec<_>>()
        })
        .collect();
    ids.sort();
    ids
}

/// Whether the disk temporary repos are on keeps `a` and `A` apart. macOS and Windows don't by
/// default.
fn disk_tells_case_apart() -> bool {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a"), "").unwrap();
    !dir.path().join("A").exists()
}

#[test]
fn imp_027_only_folders_that_differ_in_case_clash() {
    let day = "2026-09-27";
    let migrate_write: &[&str] = &["--from", "speckit", "--write"];
    let wrote = "migrate: wrote speckit\n";

    // Both unfinished, then both finished.
    for (features, specs) in [
        (
            [("001-portal", day, true), ("007-portal", day, true)],
            [
                "openspec/changes/001-portal/specs/001-portal/spec.md",
                "openspec/changes/007-portal/specs/007-portal/spec.md",
            ],
        ),
        (
            [
                ("001-portal", day, false),
                ("007-portal", "2026-10-05", false),
            ],
            [
                "openspec/specs/001-portal/spec.md",
                "openspec/specs/007-portal/spec.md",
            ],
        ),
    ] {
        let repo = features_repo(&features);
        migrated(&repo, migrate_write, wrote);
        assert_eq!(
            scenario_ids(&repo, &specs),
            ["PORTAL-001", "PORTAL-002"],
            "{specs:?}"
        );
    }

    // A finished and an unfinished one.
    let features = [("001-portal", day, false), ("007-portal", day, true)];
    let repo = features_repo(&features);
    migrated(&repo, migrate_write, wrote);
    assert!(repo
        .path()
        .join("openspec/specs/001-portal/spec.md")
        .is_file());
    for (folder, change) in [
        (
            "001-portal",
            "openspec/changes/archive/2026-09-27-001-portal",
        ),
        ("007-portal", "openspec/changes/007-portal"),
    ] {
        let copy = format!("{change}/speckit-spec.txt");
        let bytes = std::fs::read(repo.path().join(&copy))
            .unwrap_or_else(|e| panic!("{copy}, the copy of specs/{folder}/spec.md: {e}"));
        assert_eq!(bytes, feature_spec(folder, day).as_bytes(), "{copy}");
    }

    // Folders that differ only in case can't both be made on every disk.
    if !disk_tells_case_apart() {
        eprintln!("skipped: this disk doesn't tell 001-portal and 001-Portal apart");
        return;
    }
    let pair = [("001-portal", day, true), ("001-Portal", day, true)];
    let repo = features_repo(&pair);
    let names_both = |err: &str, run: &str| {
        for (folder, _, _) in &pair {
            assert!(
                err.contains(&format!("specs/{folder}")),
                "{run}: stderr does not name specs/{folder}: {err}"
            );
        }
        assert_eq!(status(&repo), "", "{run}");
    };
    for flags in [&[] as &[&str], &["--write", "--force"]] {
        let out = Command::cargo_bin("sj")
            .unwrap()
            .args(["import", "speckit"])
            .args(flags)
            .arg("--root")
            .arg(repo.path())
            .assert()
            .code(2)
            .get_output()
            .stderr
            .clone();
        let err = String::from_utf8(out).unwrap().replace('`', "");
        names_both(&err, &format!("import speckit {flags:?}"));
    }
    for args in [&["--from", "speckit"] as &[&str], migrate_write] {
        let err = refusal(repo.path(), args);
        names_both(&err, &format!("migrate {args:?}"));
    }
}

/// An open task, which leaves a Spec Kit feature unfinished without `--history`.
const UNCHECKED_TASK: &str = "- [ ] T001 Show the portal\n";

#[test]
fn imp_034_migrate_history_imports_every_feature_as_finished() {
    let repo = portal_repo(&[("tasks.md", UNCHECKED_TASK), ("plan.md", "# Plan\r\n")]);
    let source = under(&snapshot(&repo), "specs/001-portal");
    assert_eq!(source.len(), 3);

    let out = migrated(
        &repo,
        &["--from", "speckit", "--history", "--write"],
        "migrate: wrote speckit\n",
    );

    assert!(
        out.lines()
            .any(|l| l.starts_with("import specs/001-portal → 001-portal (finished, ")),
        "{out}"
    );
    let root = repo.path();
    assert!(root.join("openspec/specs/001-portal/spec.md").is_file());
    assert!(!root.join("openspec/changes/001-portal").exists());
    assert!(!root.join("specs/001-portal").exists());

    migrate(root, &["--undo"]).assert().success();
    assert_eq!(under(&snapshot(&repo), "specs/001-portal"), source);
}

#[test]
fn imp_035_the_diff_preview_shows_the_history_layout() {
    let portal = portal_repo(&[("tasks.md", UNCHECKED_TASK)]);
    let export = support::Repo::with_lib("");
    export.write(
        "docs/specs/003-export/spec.md",
        "# Feature Specification: Export\n",
    );
    export.write("docs/specs/003-export/tasks.md", UNCHECKED_TASK);
    export.commit("spec kit feature in docs/specs");
    let chosen: &[&str] = &["--specs", "docs/specs"];

    for (repo, specs, name) in [
        (&portal, &[] as &[&str], "001-portal"),
        (&export, chosen, "003-export"),
    ] {
        let before = snapshot(repo);
        let mut args = vec!["--from", "speckit"];
        args.extend(specs);
        args.extend(["--history", "--diff"]);

        let out = previewed(
            repo,
            &args,
            "migrate: speckit (dry run; --write applies it)\n",
        );

        let (_, minus, plus) = diff_lines(&out, &format!("openspec/specs/{name}/spec.md"));
        assert!(minus.is_empty(), "{out}");
        let title = format!("# {name} Specification");
        assert!(plus.contains(&title), "{out}");
        assert!(!out.contains(&format!("openspec/changes/{name}/")), "{out}");
        assert_eq!(snapshot(repo), before);
    }
}

#[test]
fn imp_036_history_without_spec_kit_is_refused() {
    let repo = openspec_repo();
    let message = "`--history` needs `--from speckit`";
    let openspec: &[&str] = &["--from", "openspec", "--history", "--write"];
    let undo: &[&str] = &["--undo", "--history"];
    let before = snapshot(&repo);

    for args in [openspec, undo] {
        migrate(repo.path(), args)
            .assert()
            .code(2)
            .stderr(predicate::str::contains(message));
        assert_eq!(snapshot(&repo), before, "{args:?}");
        assert_eq!(status(&repo), "", "{args:?}");
    }

    // With a migration to undo, the refused `--undo` leaves it in place.
    migrated(
        &repo,
        &["--from", "openspec", "--write"],
        "migrate: wrote openspec\n",
    );
    let written = snapshot(&repo);
    let manifest = std::fs::read(undo_manifest(&repo)).unwrap();
    migrate(repo.path(), undo)
        .assert()
        .code(2)
        .stderr(predicate::str::contains(message));
    assert_eq!(snapshot(&repo), written);
    assert_eq!(std::fs::read(undo_manifest(&repo)).unwrap(), manifest);
}
