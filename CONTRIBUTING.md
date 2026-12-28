# Contributing to Arunika

Use the [issue tracker](https://github.com/piscesnoir1414/arunika/issues) for bugs, gameplay feedback and feature proposals. Check existing reports first. When reporting a balance issue, include your house, site, squad composition, hero levels, dragon and equipped relics.

## Proposing a change

1. Start a focused branch from `main`. For save format changes or major gameplay revisions, describe the intended player experience in an issue first.
2. Follow the [development guide](docs/DEVELOPMENT.md). Keep gameplay fully offline, use English for player-facing text and preserve existing kingdoms.
3. Add regression tests for economy, combat or persistence changes. For interface work, inspect the affected screens at 1280 × 720 and in a resized window. Include a screenshot in the pull request.
4. Run formatting, Clippy, the release tests and a release build. Note any checks you could not run. Update the guide if controls or gameplay change.
5. Submit a pull request describing what changed, why and how to reproduce the result.

Only submit assets you have permission to contribute. Document their origin and applicable terms. Keep private saves, personal file paths, credentials, generated executables and build caches out of reports and commits.
