# AGENTS.md

Guidance for AI agents working in this repository.

## Project status

This repository (`nue`) is currently a **greenfield stub**: it contains only `README.md` with the project title. There is no application source, package manifest, Docker Compose file, CI workflow, or test suite yet.

## Cursor Cloud specific instructions

### Update script behavior

The VM update script is a no-op (`true`) because there are no language runtimes or dependencies declared in the repo. After manifests are added (for example `package.json`, `pyproject.toml`, `go.mod`), **update the update script** in Cursor environment settings to match (for example `npm install`, `uv sync`).

### Services

| Service | Required? | How to run |
|---------|-----------|------------|
| *(none)* | — | No services are defined in this repository yet. |

When services are added, document startup commands here instead of duplicating full README content.

### Lint / test / build / dev

No standard commands exist until tooling is added. Typical first steps for a new stack:

1. Add the chosen manifest and lockfile at the repo root (or under an app directory).
2. Document setup in `README.md` (install, env vars, dev server).
3. Add scripts or Makefile targets for `lint`, `test`, `build`, and `dev`.
4. Re-run environment setup so the VM update script and this section reflect the real workflow.

### Git

- Default branch: `main`
- Remote: `origin` → `https://github.com/qkal/nue`

### Gotchas

- Do not assume a monorepo, Node, Python, or Docker setup until files appear in the tree.
- `git` operations and workspace sync work; there is nothing to compile or serve locally yet.
