# Agent Rules & Guidelines

## Project files
- Don't ask to examine parent directories, stick to the project directory.
- Read `README.md` (repository summary) & `DESIGN.md` (project design).
- Read `TODO.md` for remaining enhancements. Make one narrowly scoped, atomic
  change per request; remove completed items after verification.
- Don't update `README.md` casually: beneficial additions require significant
  judgment and discernment, possibly beyond your capabilities. Longer and more
  detailed does *not* in fact equal better, because humans are not LLMs!
- Keep to an 80-column wordwrap in comments and Markdown files, where feasible.
- Use `rake -T` to see available repository tasks (requires Ruby 3.0+).

## Design constraints
- Record settled decisions in `DESIGN.md` and remove them from its open
  questions. Don't settle an open question yourself; ask.
- Don't raise the questions that `DESIGN.md` lists as deferred, and don't
  build on a guess at their answers; wait for the user to bring them up.

## Credentials
- API credentials live in `.env` (gitignored), which the `Rakefile` loads; the
  shell environment takes precedence. Never print or commit their values.
- `rake env:names` lists the variable names that `.env` defines, sans values.

## Commits
- Summarize each commit in a single terse, verb-first line ending in a period
  (e.g., "Update the backlog."). Follow it with a blank line and 1-3
  paragraphs that say what the change does and why, beyond the summary.
- Word-wrap commit messages at 72 characters at most, and aim to keep the
  summary line shorter still, ideally no more than 50 characters.
- Put identifiers in backticks in commit messages, including the summary
  line: commands (e.g., `rake`), functions, files, paths, variables.
- Commit with the Git author/committer identity (`GIT_AUTHOR_*` and
  `GIT_COMMITTER_*`) and the timezone (`TZ`) that `.env` defines, by running
  `set -a && . ./.env && set +a && git commit ...` in the same shell command.
  When amending, also pass `--reset-author`.
- Never add attribution trailers (e.g., `Co-Authored-By`) to commit messages.
