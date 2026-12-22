//! CONF-008..010 CLI scenarios from specjutsu/changes/project-config: `sj adopt`.

use crate::support;

use assert_cmd::Command;
use predicates::prelude::*;

fn adopt(root: &std::path::Path, extra: &[&str]) -> assert_cmd::assert::Assert {
    Command::cargo_bin("sj")
        .unwrap()
        .arg("adopt")
        .args(extra)
        .arg("--root")
        .arg(root)
        .assert()
}

#[test]
fn conf_008_dry_run_prints_the_config_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    support::monorepo(dir.path());
    adopt(dir.path(), &["--dry-run"])
        .success()
        .stdout(predicate::str::starts_with("schema = 1\n"))
        .stdout(predicate::str::contains("path = \"apps/app\""))
        .stdout(predicate::str::contains("runner = \"playwright\""))
        .stdout(predicate::str::contains("path = \"python/worker\""));
    assert!(!dir.path().join("specjutsu.toml").exists());
}

#[test]
fn conf_009_adopt_writes_a_file_every_command_accepts() {
    let dir = tempfile::tempdir().unwrap();
    support::monorepo(dir.path());
    adopt(dir.path(), &[]).success();
    let c = std::fs::read_to_string(dir.path().join("specjutsu.toml")).unwrap();
    assert!(c.contains("spec_root = \"openspec\""), "{c}");
    Command::cargo_bin("sj")
        .unwrap()
        .args(["trace", "--root"])
        .arg(dir.path())
        .assert()
        .success();
}

#[test]
fn conf_010_adopt_reports_packages_without_a_runner() {
    let dir = tempfile::tempdir().unwrap();
    support::monorepo(dir.path());
    adopt(dir.path(), &[])
        .success()
        .stderr(predicate::str::contains("no runner detected: packages/ui"));
}

#[test]
fn conf_010_adopt_never_overwrites_silently() {
    let dir = tempfile::tempdir().unwrap();
    support::monorepo(dir.path());
    std::fs::write(dir.path().join("specjutsu.toml"), "schema = 1\n").unwrap();
    adopt(dir.path(), &[])
        .code(2)
        .stderr(predicate::str::contains("--force"));
    assert_eq!(
        std::fs::read_to_string(dir.path().join("specjutsu.toml")).unwrap(),
        "schema = 1\n"
    );
    adopt(dir.path(), &["--force"]).success();
}

#[test]
fn conf_034_adopt_creates_the_spec_folders() {
    let cargo = "[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let dry = tempfile::tempdir().unwrap();
    std::fs::write(dry.path().join("Cargo.toml"), cargo).unwrap();
    adopt(dry.path(), &["--dry-run"]).success();
    assert!(!dry.path().join("specjutsu").exists());

    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("Cargo.toml"), cargo).unwrap();
    adopt(dir.path(), &[]).success();
    assert!(dir.path().join("specjutsu/specs").is_dir());
    assert!(dir.path().join("specjutsu/changes").is_dir());
    Command::cargo_bin("sj")
        .unwrap()
        .args(["doctor", "--root"])
        .arg(dir.path())
        .assert()
        .stdout(predicate::str::contains("missing spec root").not());
}

/// CONF-038 (specjutsu/changes/migrate-ready).
#[test]
fn conf_038_adopt_adds_the_ledger_to_gitignore_once() {
    let cargo = "[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("Cargo.toml"), cargo).unwrap();
    std::fs::write(dir.path().join(".gitignore"), "node_modules/\n").unwrap();
    adopt(dir.path(), &[]).success();
    adopt(dir.path(), &["--force"]).success();
    let ignore = std::fs::read_to_string(dir.path().join(".gitignore")).unwrap();
    let lines: Vec<&str> = ignore.lines().collect();
    assert!(lines.contains(&"node_modules/"), "{ignore}");
    assert_eq!(
        lines.iter().filter(|l| **l == ".specjutsu/ledger/").count(),
        1,
        "{ignore}"
    );

    // `sj init` does the same, creating the file when there is none.
    let fresh = tempfile::tempdir().unwrap();
    Command::cargo_bin("sj")
        .unwrap()
        .args(["init", "--root"])
        .arg(fresh.path())
        .assert()
        .success();
    let ignore = std::fs::read_to_string(fresh.path().join(".gitignore")).unwrap();
    assert_eq!(ignore, ".specjutsu/ledger/\n");
}

/// The config and the notes `sj adopt --dry-run` prints.
fn dry_run(root: &std::path::Path) -> (sj_core::config::Config, String) {
    let out = adopt(root, &["--dry-run"]).success().get_output().clone();
    let config = sj_core::config::Config::parse(&String::from_utf8(out.stdout).unwrap()).unwrap();
    (config, String::from_utf8(out.stderr).unwrap())
}

/// The package at `path`, which must hold exactly one suite, a placeholder junit one.
fn placeholder_package<'a>(
    config: &'a sj_core::config::Config,
    path: &str,
) -> &'a sj_core::config::Package {
    let pkg = config
        .packages
        .iter()
        .find(|p| p.path == path)
        .unwrap_or_else(|| panic!("no package {path} in {:?}", config.packages));
    assert_eq!(pkg.suites.len(), 1, "{pkg:?}");
    let suite = &pkg.suites[0];
    assert_eq!(suite.runner, sj_core::config::Runner::Junit);
    assert_eq!(
        suite.command.as_deref(),
        Some("TODO: a command that writes a JUnit report")
    );
    assert_eq!(suite.report.as_deref(), Some("TODO-junit.xml"));
    pkg
}

/// CONF-067 (specjutsu/changes/language-neutral-test-discovery).
#[test]
fn conf_067_adopt_gives_a_go_module_a_placeholder_junit_suite() {
    let dir = tempfile::tempdir().unwrap();
    let cargo = "[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    std::fs::write(dir.path().join("Cargo.toml"), cargo).unwrap();
    std::fs::create_dir_all(dir.path().join("go/sdk")).unwrap();
    std::fs::write(
        dir.path().join("go/sdk/go.mod"),
        "module example.com/sdk\n\ngo 1.22\n",
    )
    .unwrap();

    let (config, notes) = dry_run(dir.path());

    let sdk = placeholder_package(&config, "go/sdk");
    assert_eq!(sdk.sources, ["go/sdk/**"]);
    assert_eq!(sdk.suites[0].tests, ["go/sdk/**/*_test.go"]);
    assert!(
        notes.contains("placeholder: set command and report for go/sdk:junit\n"),
        "{notes}"
    );
    // Adopt looks for no lockfile here, so it must not say there is none.
    assert!(!notes.contains("no lockfile"), "{notes}");
}

/// CONF-068 (specjutsu/changes/language-neutral-test-discovery).
#[test]
fn conf_068_adopt_gives_ruby_and_gradle_packages_their_test_globs() {
    let dir = tempfile::tempdir().unwrap();
    for manifest in ["apps/web/Gemfile", "services/billing/build.gradle.kts"] {
        let path = dir.path().join(manifest);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "").unwrap();
    }

    let (config, _) = dry_run(dir.path());

    assert_eq!(
        placeholder_package(&config, "apps/web").suites[0].tests,
        ["apps/web/spec/**/*_spec.rb", "apps/web/test/**/*_test.rb"]
    );
    assert_eq!(
        placeholder_package(&config, "services/billing").suites[0].tests,
        [
            "services/billing/src/test/**/*.java",
            "services/billing/src/test/**/*.kt"
        ]
    );
}

/// CONF-070 (specjutsu/changes/language-neutral-test-discovery).
#[test]
fn conf_070_adopt_says_java_tests_need_a_pattern() {
    let dir = tempfile::tempdir().unwrap();
    for manifest in ["services/billing/pom.xml", "apps/web/Gemfile"] {
        let path = dir.path().join(manifest);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "").unwrap();
    }

    let (_, notes) = dry_run(dir.path());

    // Each note line is `note    <text>`.
    let java: Vec<&str> = notes
        .lines()
        .filter_map(|l| l.find("java:").map(|i| &l[i..]))
        .collect();
    assert_eq!(
        java,
        ["java: set test_pattern for services/billing:junit to find Java tests"],
        "{notes}"
    );
}

/// `pom.xml` and `build.gradle` share one set of globs, and a directory holding manifests of
/// two languages gets one junit suite with the globs of both.
#[test]
fn conf_068_manifests_in_one_directory_share_a_suite() {
    let dir = tempfile::tempdir().unwrap();
    for manifest in [
        "maven/pom.xml",
        "gradle/build.gradle",
        "both/pom.xml",
        "both/build.gradle",
        "both/Gemfile",
    ] {
        let path = dir.path().join(manifest);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "").unwrap();
    }

    let (config, _) = dry_run(dir.path());

    for pkg in ["maven", "gradle"] {
        assert_eq!(
            placeholder_package(&config, pkg).suites[0].tests,
            [
                format!("{pkg}/src/test/**/*.java"),
                format!("{pkg}/src/test/**/*.kt")
            ]
        );
    }
    let mut tests = placeholder_package(&config, "both").suites[0].tests.clone();
    tests.sort();
    assert_eq!(
        tests,
        [
            "both/spec/**/*_spec.rb",
            "both/src/test/**/*.java",
            "both/src/test/**/*.kt",
            "both/test/**/*_test.rb"
        ]
    );
}

/// The default vitest globs adopt gives the package at `path`.
fn default_js_globs(path: &str) -> String {
    format!("{path}/**/*.{{test,spec}}.{{ts,tsx,js,jsx,mts,cts}}")
}

/// A package at `path` that depends on vitest, with `config` as its `vitest.config.ts`.
fn vitest_package(root: &std::path::Path, path: &str, config: &str) {
    let dir = root.join(path);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("package.json"),
        r#"{"name":"x","devDependencies":{"vitest":"^3.0.0"}}"#,
    )
    .unwrap();
    std::fs::write(dir.join("vitest.config.ts"), config).unwrap();
}

/// The `tests` globs of the vitest suite in the package at `path`.
fn vitest_tests<'a>(config: &'a sj_core::config::Config, path: &str) -> &'a [String] {
    let suite = config
        .packages
        .iter()
        .find(|p| p.path == path)
        .and_then(|p| {
            p.suites
                .iter()
                .find(|s| s.runner == sj_core::config::Runner::Vitest)
        });
    &suite
        .unwrap_or_else(|| panic!("no vitest suite in {path}: {:?}", config.packages))
        .tests
}

/// CONF-094 (specjutsu/changes/adopt-doctor-hints).
#[test]
fn conf_094_a_vitest_config_without_a_test_include_keeps_the_default_globs() {
    let dir = tempfile::tempdir().unwrap();
    vitest_package(
        dir.path(),
        "apps/api",
        "export default {\n  test: { coverage: { include: [\"src/**\"] } },\n};\n",
    );

    let (config, notes) = dry_run(dir.path());

    assert_eq!(
        vitest_tests(&config, "apps/api"),
        [default_js_globs("apps/api")]
    );
    assert!(!notes.contains("vitest.config.ts"), "{notes}");
}

/// CONF-092 (specjutsu/changes/adopt-doctor-hints).
#[test]
fn conf_092_a_literal_include_becomes_the_suites_tests() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    // Were the config run, its first statement would write `ran.txt` beside it.
    vitest_package(
        r,
        "apps/api",
        r#"process.getBuiltinModule("node:fs").writeFileSync(new URL("./ran.txt", import.meta.url), "ran");
import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    include: ["src/**/*.test.ts", './unit/**/*.spec.ts'],
    coverage: { include: ["lib/**"] },
  },
});
"#,
    );
    // The default globs would claim this file; the config's include doesn't.
    std::fs::create_dir_all(r.join("apps/api/test/smoke")).unwrap();
    std::fs::write(r.join("apps/api/test/smoke/health.test.ts"), "").unwrap();

    let (config, notes) = dry_run(r);

    assert_eq!(
        vitest_tests(&config, "apps/api"),
        ["apps/api/src/**/*.test.ts", "apps/api/unit/**/*.spec.ts"]
    );
    assert!(!notes.contains("vitest.config.ts"), "{notes}");
    assert!(!r.join("apps/api/ran.txt").exists());
    assert!(!r.join("ran.txt").exists());
}

/// CONF-093 (specjutsu/changes/adopt-doctor-hints).
#[test]
fn conf_093_an_include_adopt_cant_use_falls_back_to_the_default_globs() {
    // Each case is a package folder and the body of its config object.
    let cases = [
        ("apps/api", "test: { include: testGlobs }"),
        (
            "apps/spread",
            r#"test: { include: [...shared, "src/**/*.test.ts"] }"#,
        ),
        (
            "apps/extglob",
            r#"test: { include: ["src/**/*.test.?(c|m)ts"] }"#,
        ),
        (
            "apps/group",
            r#"test: { include: ["src/**/*.(test|spec).ts"] }"#,
        ),
        (
            "apps/brace-range",
            r#"test: { include: ["src/shard{1..3}/*.test.ts"] }"#,
        ),
        (
            "apps/parent",
            r#"test: { include: ["../shared/**/*.test.ts"] }"#,
        ),
        (
            "apps/absolute",
            r#"test: { include: ["/srv/**/*.test.ts"] }"#,
        ),
        (
            "apps/negated",
            r#"test: { include: ["!src/**/*.test.ts"] }"#,
        ),
        (
            "apps/top-root",
            r#"root: "src", test: { include: ["**/*.test.ts"] }"#,
        ),
        (
            "apps/test-root",
            r#"test: { include: ["**/*.test.ts"], root: "src" }"#,
        ),
        (
            "apps/test-dir",
            r#"test: { include: ["**/*.test.ts"], dir: "src" }"#,
        ),
        ("apps/projects", r#"test: { projects: ["unit"] }"#),
        (
            "apps/workspace",
            r#"test: { workspace: "./vitest.workspace.ts" }"#,
        ),
    ];
    let dir = tempfile::tempdir().unwrap();
    for (path, body) in cases {
        vitest_package(dir.path(), path, &format!("export default {{ {body} }};\n"));
    }

    let (config, notes) = dry_run(dir.path());

    for (path, body) in cases {
        assert_eq!(
            vitest_tests(&config, path),
            [default_js_globs(path)],
            "case {path}: {body}"
        );
        let file = format!("{path}/vitest.config.ts");
        let named: Vec<&str> = notes.lines().filter(|l| l.contains(&file)).collect();
        assert_eq!(
            named,
            [format!(
                "note    vitest: could not use include from {file}; check the tests of {path}:vitest"
            )],
            "case {path}: {body}\n{notes}"
        );
    }
}

/// CONF-095 (specjutsu/changes/adopt-doctor-hints).
#[test]
fn conf_095_other_vitest_configs_are_named_not_adopted() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    vitest_package(
        r,
        "apps/api",
        "export default { test: { include: [\"src/**/*.test.ts\"] } };\n",
    );
    std::fs::create_dir_all(r.join("apps/web")).unwrap();
    for (file, text) in [
        (
            "apps/api/vitest.deployed.config.ts",
            "export default { test: { include: [\"test/**/*.test.ts\"] } };\n",
        ),
        ("apps/api/vitest.config.smoke.ts", "export default {};\n"),
        (
            "apps/api/vitest.config.d.ts",
            "declare const config: object;\nexport default config;\n",
        ),
        ("apps/web/package.json", r#"{"name":"web"}"#),
        ("apps/web/vitest.deployed.config.ts", "export default {};\n"),
    ] {
        std::fs::write(r.join(file), text).unwrap();
    }

    let (config, notes) = dry_run(r);

    let api = config.packages.iter().find(|p| p.path == "apps/api");
    assert_eq!(api.map(|p| p.suites.len()), Some(1), "{config:?}");
    assert_eq!(
        vitest_tests(&config, "apps/api"),
        ["apps/api/src/**/*.test.ts"]
    );
    assert!(
        config
            .packages
            .iter()
            .filter(|p| p.path == "apps/web")
            .all(|p| p.suites.is_empty()),
        "{config:?}"
    );

    let mut named: Vec<&str> = notes
        .lines()
        .filter(|l| l.contains("is not a suite"))
        .collect();
    named.sort();
    assert_eq!(
        named,
        [
            "apps/api/vitest.config.smoke.ts",
            "apps/api/vitest.deployed.config.ts",
            "apps/web/vitest.deployed.config.ts",
        ]
        .map(|file| format!(
            "note    vitest: {file} is not a suite; add one by hand if its tests prove scenarios"
        )),
        "{notes}"
    );
    assert!(!notes.contains("vitest.config.d.ts"), "{notes}");
}

/// CONF-100 (specjutsu/changes/adopt-ignores-type-files).
#[test]
fn conf_100_a_type_declaration_is_not_a_vitest_config() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    vitest_package(r, "apps/api", "export default {};\n");
    std::fs::write(
        r.join("apps/api/vitest.config.smoke.ts"),
        "export default {};\n",
    )
    .unwrap();
    for file in [
        "apps/api/vitest.config.smoke.d.ts",
        "apps/api/vitest.config.smoke.d.mts",
        "apps/api/vitest.config.smoke.d.cts",
    ] {
        std::fs::write(
            r.join(file),
            "declare const config: object;\nexport default config;\n",
        )
        .unwrap();
    }

    let (_, notes) = dry_run(r);

    let named: Vec<&str> = notes
        .lines()
        .filter(|l| l.contains("is not a suite"))
        .collect();
    assert_eq!(
        named,
        ["note    vitest: apps/api/vitest.config.smoke.ts is not a suite; add one by hand if its tests prove scenarios"],
        "{notes}"
    );
}
