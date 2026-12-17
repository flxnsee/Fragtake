# Contributing to Fragtake

## Start with an issue

Search the backlog first. Open one issue per task and give it a short title that describes the result, such as "Keep audio in sync after seeking". Include enough context to explain the problem and list the checks that would resolve it. Add a label and a milestone when you know where the work belongs.

For bugs, include the steps, expected behavior, actual behavior and relevant versions. For experiments, record the setup, measurements and limitations. Keep private recordings, account details, local paths and credentials out of public reports.

## Create a branch

Start every task on a separate branch from the latest `main`, including small fixes and documentation changes. Use `<type>/<short-description>`, such as `feat/demo-parser` or `fix/audio-sync`. Use lowercase letters and separate words with hyphens. Branch names must contain no digits. Link the issue in the pull request.

```sh
git fetch origin
git switch --no-track -c research/demo-parser-coverage origin/main
```

Use one of these prefixes for branches, commits and pull requests: `feat`, `fix`, `docs`, `test`, `refactor`, `research`, `build`, `ci`, `chore`, `perf`, `style` or `revert`. Keep unrelated work on its own branch. Never commit directly to `main`.

## Commit each feature

Commit each completed feature with its tests before starting the next one. Split unrelated changes into separate commits. Review the staged diff and run the relevant checks first.

Follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/). Write the summary in the imperative, use an optional scope and omit the final period.

```text
feat(parser): index kills by round
fix(export): keep audio in sync after seeking
docs: explain how to test a local capture
```

Use your own Git identity. Credit only people who contributed to the change. Leave tool signatures, promotional footers and automatic attribution out of commits, pull requests and project files.

## Open a pull request

Target `main` and use the same title format as a commit. Link the issue with `Closes #123` if the change resolves it. Explain what changed and how you checked it. Call out any tests you could not run. Review the diff for unrelated files before merging.

The checks validate the branch name, pull request title, non-merge commit subjects and whitespace. Dependency review blocks new dependencies with known high or critical vulnerabilities. Resolve review conversations before merging.

## Writing style

Write the product interface, code, documentation and GitHub discussions in English. Use plain language, straight quotes and ordinary hyphens. Describe what someone can do, what happened or what they need to check. Skip slogans and filler. Preserve exact names, code and diagnostic output when quoting them.
