# Contributing

## Language

Everything in the repository is written in English: code, comments, messages, tests, documentation and markdown. So are commit messages, pull requests, issues and review comments. The Spanish translation dictionary (`APP_ES`) is product content, not documentation, and stays in Spanish; so does test data where the text itself is what is tested (Unicode, Spanish locale formatting). The decision is in wx-angular's [`docs/decisions/0001-english-texts.md`](../wx-angular/docs/decisions/0001-english-texts.md).

## Authorship and responsibility

Whoever makes a commit and pushes it is its author and the sole person responsible for it, whether it was written by hand or with the help of tools. AI is a tool, like the editor, the compiler or the linter: it is not an author, co-author or reviewer.

- **No attribution to AI.** Forbidden in commits, pull requests, issues and comments: `Co-Authored-By` or `Generated-by` trailers that name an AI, "Generated with…" lines and any other mention that presents it as an author.
- **No actions on behalf of AI.** An AI, a bot or an AI app (GitHub App, service account) must not create commits, pull requests, issues, reviews or comments with its own identity.
- **Review before sending.** Before committing, the author reviews and understands every change, and answers for it as if they had written it by hand. If they use an agent to prepare the commit or the push, it does so at their request, with their git identity and after they have seen the change.

The rules for coding agents are in "Authorship" in [`AGENTS.md`](AGENTS.md).

### Check

After cloning, run `pnpm hooks` once: it enables the `.githooks/commit-msg` hook, which rejects the commit if its message attributes the change to an AI or if the author or committer is an AI or a bot. `Co-Authored-By` between people is still allowed. `pnpm authorship` applies the same check to every commit on the branch, and is part of `pnpm check`.

A local hook can be skipped with `git commit --no-verify`: do not do it. If an assistant or a bot appears that the list does not recognize, add it to the `ai` variable of the hook.

## Before sending a change

- `pnpm check` passes (format, types, generated client, API coverage, tests, build and authorship) against the current wx-angular build (`pnpm libs`).
- If the change touches a flow the end-to-end suite covers, `pnpm e2e` passes too.
- If the API contract changed: `pnpm api:pull && pnpm api:generate`, and the generated diff is part of the change. `pnpm api:outdated` says whether it changed.
- What any app would need goes to wx-angular, with its own change, entry in its `CHANGELOG.md` and, for a design decision, a record in its `docs/decisions/`.
