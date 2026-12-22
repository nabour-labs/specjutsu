# Refused cleanup

If `remove` or `-d` refuses, check what is left
(`git status` in the worktree, `git log origin/<default>..<branch>`) and ask before using
`--force` or `-D`. After a squash or rebase merge `-d` usually refuses; when `gh pr view`
shows the PR merged, say so when you ask.
<!-- specjutsu:generated 90d9bbcff6c7f784 -->
