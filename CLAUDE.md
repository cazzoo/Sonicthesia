# Working rules for Claude on Sonicthesia

## Model roles (cost control): binding

- **Opus (the main session) thinks, it does not implement.** It handles:
  - design: mockups, specs, visual decisions;
  - planning: plans, task briefs, and pseudo-code or logic for hard parts;
  - orchestration: dispatching, ledgers, rulings;
  - judgment: the final whole-branch review.
- **Opus never writes or edits production code, tests, build files or repo docs itself**, not even a one-line fix. Every change to the repository is delegated to a subagent.
- **Delegate by complexity, always with an explicit `model`.** An Agent call without `model` inherits Opus, which is the cost this rule exists to avoid.
  - `haiku` handles mechanical work:
    - the brief already contains the code or pseudo-code;
    - single-file fixes, renames, sweeps, doc and notes edits;
    - regenerating screenshots, running test suites;
    - scoped re-reviews of small fix diffs.
  - `sonnet` handles judgment work:
    - multi-file integration, debugging, unclear root causes;
    - work from a prose description;
    - per-task code reviews.
- **To make a task cheap, make the brief precise.** For complex logic, Opus writes the pseudo-code, exact signatures and test cases in the brief. A Haiku or Sonnet agent then transcribes and tests it.
- **Exploration is delegated too.** For wide code reading (mapping a subsystem before planning), dispatch an `Explore` agent on `sonnet` or `haiku`, and keep only its conclusions.
- **Opus may still read small, targeted snippets** when it needs one fact to make a decision.

## Other project rules

- The redesign spec is `docs/superpowers/specs/2026-12-20-ui-redesign-design.md`; plans live in `docs/superpowers/plans/`. The visual language and the kit index are in `design/STUDIO_STAGE.md`.
- Every batch follows the same order: mockups (Opus), then user approval, then a plan (Opus), then the build (Sonnet or Haiku), then a review, then screenshots, then the merge.
- Use only public-domain song titles in mockups, fixtures and screenshots, and no real people's data.
- Never put model names in code, docs or artifacts, except in commit trailers.
