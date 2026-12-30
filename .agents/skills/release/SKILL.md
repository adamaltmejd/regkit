---
name: release
description: >-
  Release workflow. Use when the user explicitly asks to
  release the toolkit: dispatch `release.yml`, read a red release run, review the
  catalog diff after publish, deploy an older release by hand, or recover a release.
  Usage: /release
---

# Release

**Never dispatch a release unless the maintainer or the user explicitly asks for one.**

One dispatch of `.github/workflows/release.yml` makes a release. Main is versionless
(`crates/reg-meta/Cargo.toml` says `0.0.0-dev`); the workflow sets the version in its
own tree (`scripts/set-version.sh`): the newest `vX.Y.Z` tag plus one minor. The export
gate keeps its own committed version, which PR CI checks against the previous release
(`crates/xtask/tests/release_versions.rs`); the plugin takes the toolkit's
(crates/DESIGN.md, "Distribution"). Every release publishes on its own; nothing waits for
a reader. The workflow header has the job graph; `scripts/release-build.sh` has steps
8a–8e.

## Upgrade notes

`plugins/regkit/UPGRADING.md` says what an existing project must change, per release. The
PR that makes a breaking change adds the entry (AGENTS.md, "Maturity and compatibility").
Link the gate's "What changed" in `research/references/export-gate.md` rather
than repeating it. Before dispatch, check the merged PRs since the previous release for a
breaking change without an entry.

## Dispatch

Release when a change should reach users. Not while a multi-PR change is half merged:
check for an open stack first. List open PR numbers only
(`gh pr list --state open --json number --jq '.[].number'`) and read any of them
through `cargo xtask gh-issue view <n>`, never their raw titles or bodies. Then dispatch
on main; the run releases main's head at the dispatch:

```sh
gh workflow run release.yml --ref main
```

That commit must be strictly ahead of the previous release and its `ci.yml` green (the
`wait-ci` job). Watch the run in the background (`gh run watch <id> --exit-status`) and
report its URL. Main keeps moving during the run; a later merge goes into the next
release.

The release builds its catalog from the pinned inputs at that commit, and nothing built
the real catalog after the merges before it. So a PR whose curation needs a re-lock is
locked and built on the build VM before it merges (the build-db skill,
`lock <register…> build`).

No steward checks a release before it publishes: each steward's bump is the check, and a
red one publishes nothing there. Before a release that retires ids or changes the order
code, run the steward holdings check on the build VM, which re-locks the steward first
(the build-db skill, `build holdings swecov`).

`-f stop_at_draft=true` stops after the draft holds every asset: a rehearsal, and the way
to see a fault in the full build before publishing, as before a large release. It skips
`image`, `deploy`, `plugin`, `stewards` and `homebrew`. Read the draft, then delete it
(`gh release delete vX.Y.Z --yes`; a draft has no tag).

## A red run

- `resolve`: not dispatched on main, the commit is not strictly ahead of the previous
  release, or the version (from the tags) disagrees with the newest published release.
- `wait-ci`: `ci.yml` is red or missing on the commit. Fix main and dispatch again.
- `binaries`: a leg failed. A runner fault: `gh run rerun <run> --failed`. A binary
  added to the matrix needs its own smoke case and its name in `publish`'s set.
- `catalog`: the summary names the step. The job first runs the version lints
  (`release_versions`) against the previous release: a red one means a gate or schema
  change merged without its version bump; fix it on main. 8a builds from the pinned
  inputs (output in the runner's private folder only), 8b `reg-build compare` (8a's build
  has verified the file), 8c `reg-build diff` (exit 2 is an error), 8d release
  conformance, 8e `zstd -19 -T0`. A compare refusal across a schema bump
  (`schema N is not comparable`) needs a reviewed procedure change. If server admission
  times out in 8d, raise `SERVER_READY_SECONDS` in a reviewed PR.
- `publish`: a draft for the version exists at another commit, an upload found a
  different digest, or the draft changed before publication. See Recovery.
- `image` (beside `publish`: builds, smoke-tests and pushes the server image from the
  run's catalog; `deploy` ships it later): a red one holds back `deploy` and `plugin`.
  Re-run it with `gh run rerun <run> --failed`; both follow.
- `deploy`, `plugin`, `stewards` or `homebrew`: the release is out. Re-run the failed
  job (`gh run rerun <run> --failed`), or deploy by hand (Recovery). `deploy` waits for
  green CI on the tag's commit and ships the image `image` smoke-tested. `homebrew`
  rewrites `Formula/regkit.rb` in the tap `adamaltmejd/homebrew-tap` (secret
  `HOMEBREW_TAP_TOKEN`) and only for the newest release. A red steward
  Bump or Main run is a steward task and never holds up the toolkit (below).
  Treat a red `deploy` or `plugin` as visible to users: they keep the previous plugin,
  and `install.sh` tells them at each session start that it is behind, with nothing to
  update to. If `plugin`'s tag push is refused, run `bash scripts/publish-plugin.sh X.Y.Z`
  by hand from a checkout of the tag `vX.Y.Z`, only while it is the newest release.

Never: re-upload, delete or edit a published asset; edit tests to get a pass; adjust
the census; publish a draft by hand (the deploy and steward jobs would not run).

8d prints `release order: N tables sampled, M blocked` in the summary. A sample where
most tables are blocked covers little: tell the maintainer. A census/server
disagreement fails 8d and needs the maintainer's call. By hand on a real artifact:
`REG_ARTIFACT_DIR=<dir> [REG_CATALOG=<steward>] cargo test -p reg-conformance --test release`
(`conformance/README.md`; `scripts/release-build.sh` runs it, `steward-build.yml` for a
steward pair).

## After publish: the catalog diff review

When 8c found changes (the `catalog` summary; the run's `release-evidence-X.Y.Z` artifact
holds the whole text diff), start a fresh review agent on the diff. Its brief:
id changes (verify's count), removed tables or columns, cross-schema lines, description
churn, anything the merged PRs do not explain. It appends a `Catalog review: ok` or
`Catalog review: fix` section, with the lines it questions, to the release notes
of that same tag, never the latest: `gh release view vX.Y.Z --json body --jq .body >
notes.md`, append, then `gh release edit vX.Y.Z --notes-file notes.md`. A `fix`
verdict becomes an OPS task whose PR ships in the next release. An empty diff needs no
review; the notes already say the catalog is unchanged.

The notes are the merged PR titles since the previous release plus the build report,
verify, diff and conformance lines. Add a line by hand when the release changes a
reusable steward workflow's inputs (`steward-build.yml`, `steward-deploy.yml`,
`steward-bump.yml`) or `HOLDINGS_SCHEMA_VERSION`. Notes stay editable; assets do not.

## A stuck steward bump

Every release dispatches each steward's `bump.yml`, which runs the `steward-bump.yml` of
the release the steward pins: it re-locks, merges on its pin check and dispatches the
release build (reg_webapp/DESIGN.md, "Steward repositories"). A red Bump or Main run
leaves the steward on its last good release. A fault in the toolkit is fixed forward and
ships with the next release. A change the steward must make that also works with the
pinned toolkit goes on its `main`; then dispatch `main.yml` there if the bump had
merged, else `bump.yml`.

A steward that cannot take the new release without its own change (a re-lock conflict, a
holdings refusal, a renamed asset or workflow input, a bump that fails to download or
read the new release's assets) is paired by hand: one PR in the steward with the change,
`toolkit.toml` and every `steward-*.yml@v…` ref moved together (the pin check refuses a
partial move), re-locked against the new base with that release's `reg-build`
(`reg-build lock` then `reg-build pin`, as the bump does); merge it, then
`gh workflow run main.yml --ref main` in the steward. A bump that stopped after pushing
`bump/vX.Y.Z` leaves that branch, maybe with its PR: close it and delete the branch.

## Recovery

- A bad published release is fixed forward: the fix merges and the next release ships
  it.
- Put an older release back on regkit.se:
  `gh workflow run container-build.yml --ref main -f tag=vX.Y.Z` (server, SPA and edge
  worker from that tag's commit, its catalog baked). Releases from v0.113.0 on; don't
  dispatch an older one.
- `publish` failed before publication: a draft may exist (a failure before
  `Create the draft` leaves none). Retry first with `gh run rerun <run> --failed`: it
  reuses the run's artifacts, so every digest matches. A fresh dispatch rebuilds the
  binaries, and its upload of one that differs by a byte refuses the earlier draft's
  asset. Only when the draft is unusable, delete it, and
  only after `gh release view vX.Y.Z --json isDraft --jq .isDraft` says `true` for that
  explicit tag (a draft has no git tag, so nothing points at it):
  `gh release delete vX.Y.Z --yes`. Never delete a published release.
- `publish` failed after it published (its tag check, or a lost response): there is no
  resume, since a re-run refuses the published tag and `deploy`, `plugin`, `stewards`
  and `homebrew` never ran. First confirm the tag is the run's commit:
  `gh api repos/adamaltmejd/regkit/commits/tags/vX.Y.Z --jq .sha`
  must equal the SHA in the run's `resolve` summary. If it differs, stop: deploy
  nothing, bump nothing, and fix forward with the next release. If it matches, deploy
  with the break-glass dispatch above (`-f tag=vX.Y.Z`). Once it is deployed, move the
  plugin from a checkout of the tag (`bash scripts/publish-plugin.sh X.Y.Z`, only while
  it is the newest release). Then dispatch each steward's bump by hand:
  `gh workflow run bump.yml --repo <owner/repo> --ref main` for every
  repository in the variable `STEWARD_REPOS`. If `vX.Y.Z` is still the newest
  release (`gh release view --json tagName --jq .tagName`), update the tap by hand:
  download `SHA256SUMS`, check it against the asset digest
  `gh release view vX.Y.Z --json assets` lists, run
  `bash scripts/homebrew-formula.sh vX.Y.Z SHA256SUMS <tap clone>` in a clone of
  `adamaltmejd/homebrew-tap`, and commit and push only `Formula/regkit.rb`.
