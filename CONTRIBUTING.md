# Contributing to Niri Spatial

Thanks for your interest in contributing to Niri Spatial.

Niri Spatial is an independently maintained compositor derived from [Niri](https://github.com/niri-wm/niri). Contributions here should focus on the Plane model, Z-axis navigation, workspace alignment, monitor behavior affected by Planes, or regressions introduced by the spatial changes.

## Where to report an issue

- Report Plane, spatial navigation, workspace alignment, and Niri Spatial-specific regressions in this repository's [Issues](https://github.com/niri-spatial/niri/issues).
- For an issue that also reproduces on upstream Niri without the spatial changes, check the [upstream issue tracker](https://github.com/niri-wm/niri/issues).
- Include your Niri Spatial commit, distribution, hardware/output setup, relevant configuration, reproduction steps, and logs when applicable.

## Pull requests

- Keep each change focused and explain the behavior it changes.
- Add or update regression tests for layout, workspace, and Plane behavior.
- Preserve existing Niri behavior unless a change is required by the spatial model.
- Update documentation when user-visible behavior or configuration changes.
- Be explicit about manual testing, especially for Overview, floating windows, output changes, and multi-monitor behavior.

## Local checks

Use the repository's Nix development environment where available, then run the relevant checks:

```sh
cargo fmt --check
cargo test layout::plane::tests
cargo test layout::tests
cargo test -p niri-ipc workspace_des
cargo clippy --all-targets -- -A clippy::large_unopt_stack_frames
cargo build --release
```

Not every change needs every check, but layout and workspace changes should receive the full relevant test coverage. Do not claim physical multi-monitor validation unless it was performed on real outputs.

## Upstream attribution

Niri Spatial retains code and documentation from the upstream Niri project. Keep existing copyright and license notices intact, and make new changes clear in commit messages and pull requests. The project is licensed under GPL-3.0-or-later; see [LICENSE](LICENSE).
