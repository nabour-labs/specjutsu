## 1. Keep the source spec
Files: crates/sj-core/src/import/speckit.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**, README.md, site/manual.html, CHANGELOG.md
- [ ] 1.1 Copy spec.md to speckit-spec.md.orig in the change folder, and add it to the output lists IMP-002 and IMP-003's tests assert (IMP-023)
- [ ] 1.2 Refuse a feature that holds its own speckit-spec.md.orig (IMP-025)
- [ ] 1.3 Skip FR lines inside code fences (IMP-005, IMP-024)
- [ ] 1.4 CHANGELOG entry; README (the kept list, "Some of `spec.md` isn't carried over" and the advice before removing sources, FR items outside code fences, the new exit 2 that `--force` doesn't bypass) and manual (import entry, speckit migrate row) (no-scenario: docs)
