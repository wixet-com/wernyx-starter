# Contributing

## Language

Everything in the repository is written in English: code, comments, messages, OpenAPI descriptions, documentation, and markdown. So are commit messages, pull requests, issues, and review comments. Test data may be in another language when the text itself is what is tested (names, Unicode, normalization). The rule is in the “Language” section of [`AGENTS.md`](AGENTS.md).

## Authorship and responsibility

The person who commits and pushes a change is its author and is solely responsible for it, whether it was written by hand or with tools. AI is a tool, like an editor, compiler, or linter: it is not an author, co-author, or reviewer.

- **No AI attribution.** Commits, pull requests, issues, and comments must not include `Co-Authored-By` or `Generated-by` trailers naming an AI, “Generated with…” lines, or any other wording presenting AI as an author.
- **No actions under an AI identity.** An AI, bot, or AI application (GitHub App or service account) must not create commits, pull requests, issues, reviews, or comments under its own identity.
- **Review before submitting.** Before committing, the author reviews and understands every change and takes responsibility as if they had written it by hand. An agent may prepare a commit or push only at the author's request, using their Git identity, and after they have seen the changes.

Coding agent rules are in the “Authorship” section of [`AGENTS.md`](AGENTS.md).

### Enforcement

After cloning, run `git config core.hooksPath .githooks` once to enable `.githooks/commit-msg` (`new-app` does it for a new application). It rejects commits whose messages attribute changes to AI or whose author or committer is an AI or bot. Human `Co-Authored-By` attribution remains allowed. `just authorship` in a backend directory applies the same check to all commits on the branch.

A local hook can be bypassed with `git commit --no-verify`: do not do this. If an assistant or bot is not recognized, add it to the hook's `ai` variable.

## License of contributions

The project is licensed under `MIT` (see `LICENSE`). Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work by you shall be licensed under the MIT license, without any additional terms or conditions.
