# Code architecture graph

Sonicthesia's code architecture graph is generated with [Graphify](https://github.com/Graphify-Labs/graphify).

## What is generated

- `.graphify/graph.json`: machine-readable code knowledge graph (symbols and relationships).
- `.graphify/GRAPH_REPORT.md`: human-readable overview of the extracted architecture.
- The complete Graphify output, including its HTML explorer, is uploaded as the
  `sonicthesia-code-graph` GitHub Actions artifact for 14 days.

The graph is generated from source code only. Graphify uses local Tree-sitter
parsing; no LLM backend or external model API is used. Documentation and other
non-code material are intentionally not sent to an external service.

## Automation

The `Code architecture graph` workflow runs on pushes to `master` and this
integration branch, on pull requests targeting `master`, and manually via
`workflow_dispatch`.

On pushes to `master`, the workflow refreshes the two tracked files under
`.graphify/`. Pull-request runs only upload the generated artifact; they do not
write back to the pull-request branch.

Graphify is pinned in the workflow to `graphifyy==0.9.132` for reproducibility.
Update that pin deliberately when adopting a newer release.

## Local use

Install the same version and build the graph from the repository root:

```sh
uv tool install --python 3.13 "graphifyy==0.9.132"
GRAPHIFY_BACKEND=none graphify extract . --code-only
graphify cluster-only .
```

Useful queries against the generated graph:

```sh
graphify query "How do MIDI input, audio playback and rendering connect?"
graphify explain "neothesia-core"
graphify path "midi-io" "neothesia"
```
