# GitHub access and repository settings

Use `main` for releases and `develop` for integration in `ducntvt/android-hub`.
See [Contributing](../../CONTRIBUTING.md) for branch and PR conventions.

## Access

Use a GitHub account that owns the repo or has been invited. The profile URL
`https://github.com/ducntvt` is not itself a repository remote.

With GitHub CLI:

```bash
gh auth login --hostname github.com --web
gh api user --jq .login
gh auth setup-git
gh repo view ducntvt/android-hub --json nameWithOwner,isPrivate,viewerPermission
```

Choose the intended account in the browser. Do not paste a token/password into
chat, docs, scripts or Git remotes. A private-repository 404 can mean either
an incorrect repository name or missing access. Check the active account and
ask the repository owner to confirm access.

Invited users can then clone:

```bash
git clone https://github.com/ducntvt/android-hub.git
cd android-hub
```

## What belongs in Git

Include the three crates, scripts, tests, metrics source, both Cargo.lock files,
maintained docs, architecture records and required build resources (DEX, protocol,
SDK and image manifests, scrcpy, fonts, notices and logo). Build resources are not caches. Keep the local app, targets,
credentials, Android data, downloaded SDK/images and QA bundles out of Git.

Historical `docs/reports` may contain local paths or verbose diagnostic logs. Review
new evidence before sharing it. A private repo is still shared with its
collaborators; do not upload credentials, tokens, Google account data or device disks.
Do not discard provenance or break links blindly to reduce the file count.

For publishing instructions see [Releasing](RELEASING.md).

## Repository settings

- Keep visibility private and default branch `main`.
- Invite collaborators explicitly; use PRs for subsequent changes.
- Prefer checks before merging and block force-push/delete for shared branches.
- Protect published `v*` tags against rewriting/deletion where supported.
- Do not require another reviewer's approval for a solo-maintained repository.
- CI is defined in `.github/workflows/ci.yml`; enable required status checks only
  after the first successful run, selecting the check actually shown on the PR.
- Current binary releases use ad-hoc signatures; no Apple signing secrets are needed.
  Developer ID/notarization is a separate future setup.

Branch/tag ruleset availability depends on repository visibility and the account's
plan; see [GitHub rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets).
