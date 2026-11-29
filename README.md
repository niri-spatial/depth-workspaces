<h1 align="center">Niri Spatial</h1>
<p align="center">Depth-oriented workspaces for the niri Wayland compositor.</p>

<p align="center">
    <a href="https://matrix.to/#/#niri:matrix.org"><img alt="Upstream Niri Matrix" src="https://img.shields.io/badge/chat-upstream%20Matrix-blue?logo=matrix"></a>
    <a href="https://github.com/niri-spatial/depth-workspaces/blob/main/LICENSE"><img alt="GitHub License" src="https://img.shields.io/github/license/niri-spatial/depth-workspaces"></a>
    <a href="https://github.com/niri-spatial/depth-workspaces/releases"><img alt="GitHub Releases" src="https://img.shields.io/github/v/release/niri-spatial/depth-workspaces?logo=github"></a>
</p>

<p align="center">
    <a href="https://niri-wm.github.io/niri/Getting-Started.html">Niri setup guide</a> |
    <a href="https://niri-wm.github.io/niri/Configuration%3A-Introduction.html">Configuration</a> |
    <a href="https://github.com/niri-spatial/depth-workspaces/issues">Issues</a> |
    <a href="https://github.com/niri-wm/niri">Upstream Niri</a>
</p>

<p align="center">The screenshot below shows the upstream Niri foundation, not the Plane interface.</p>

<img width="1280" height="720" alt="Upstream niri compositor with a few windows open" src="https://github.com/user-attachments/assets/dea5909e-1859-4aaa-9d88-d37f9663e00b" />

## About

**Niri Spatial** is an independently maintained compositor derived from [niri](https://github.com/niri-wm/niri). It keeps Niri's scrollable-tiling Wayland foundation and adds depth-oriented **Planes**, creating a third spatial dimension for organizing workspaces.

Niri Spatial is not an official Niri release and is maintained separately by the `niri-spatial` organization. The upstream compositor, its documentation, and its community remain credited below.

Windows are arranged in columns on an infinite strip going to the right.
Opening a new window never causes existing windows to resize.

Every monitor has its own separate window strip.
Windows can never "overflow" onto an adjacent monitor.

Workspaces are dynamic and arranged vertically.
Every monitor has an independent set of workspaces, and there's always one empty workspace present all the way down.

The workspace arrangement is preserved across disconnecting and connecting monitors where it makes sense.
When a monitor disconnects, its workspaces will move to another monitor, but upon reconnection they will move back to the original monitor.

## Niri foundation features

- Built from the ground up for scrollable tiling
- [Dynamic workspaces](https://niri-wm.github.io/niri/Workspaces.html) like in GNOME
- An [Overview](https://github.com/user-attachments/assets/379a5d1f-acdb-4c11-b36c-e85fd91f0995) that zooms out workspaces and windows
- Built-in screenshot UI
- Monitor and window screencasting through xdg-desktop-portal-gnome
    - You can [block out](https://niri-wm.github.io/niri/Configuration%3A-Window-Rules.html#block-out-from) sensitive windows from screencasts
    - [Dynamic cast target](https://niri-wm.github.io/niri/Screencasting.html#dynamic-screencast-target) that can change what it shows on the go
- [Touchpad](https://github.com/niri-wm/niri/assets/1794388/946a910e-9bec-4cd1-a923-4a9421707515) and [mouse](https://github.com/niri-wm/niri/assets/1794388/8464e65d-4bf2-44fa-8c8e-5883355bd000) gestures
- Group windows into [tabs](https://niri-wm.github.io/niri/Tabs.html)
- Configurable layout: gaps, borders, struts, window sizes
- [Gradient borders](https://niri-wm.github.io/niri/Configuration%3A-Layout.html#gradients) with Oklab and Oklch support
- [Background blur](https://niri-wm.github.io/niri/Window-Effects.html) for windows and layer-shell surfaces
- [Animations](https://github.com/niri-wm/niri/assets/1794388/ce178da2-af9e-4c51-876f-8709c241d95e) with support for [custom shaders](https://github.com/niri-wm/niri/assets/1794388/27a238d6-0a22-4692-b794-30dc7a626fad)
- Live-reloading config
- Works with [screen readers](https://niri-wm.github.io/niri/Accessibility.html)

## Spatial Workspaces

The central addition is a Z-depth layer called a **Plane**. Each monitor has its own Plane sequence, and each Plane contains its own vertical workspace sequence. Windows continue to use Niri's horizontal scrollable columns within a workspace.

- **Z-axis navigation:** move to the previous Plane with `Mod+U` and the next Plane with `Mod+I`.
- **Shared Y position:** all Planes on the same monitor share the active vertical workspace index. Moving in depth keeps the selected row aligned; missing rows are filled with empty workspaces.
- **Bounded Plane growth:** the sequence keeps an empty boundary Plane at each end. Filling an edge Plane with a window or named workspace replenishes one empty Plane beyond it. Merely navigating to an unused boundary does not create an unlimited stack of empty Planes.
- **Overview support:** Plane navigation remains available while the Overview is open.
- **Monitor-aware layout:** Plane stacks belong to their monitor and participate in workspace restoration when outputs disconnect and reconnect.

### Local validation

The latest full local validation reported for this development branch completed successfully on NixOS:

- `cargo fmt --check`
- `cargo test layout::plane::tests`
- `cargo test layout::tests` — 159 tests passed
- `cargo test -p niri-ipc workspace_des` — 1 test passed
- `cargo clippy --all-targets -- -A clippy::large_unopt_stack_frames`
- `cargo build --release`

These are developer-reported local results, not a claim that GitHub Actions has already completed on this independent repository. Hardware coverage is still being expanded. In particular, real multi-monitor hotplug and disconnect/reconnect behavior need further physical-device validation.

## Niri foundation video

The following video demonstrates the upstream Niri compositor. It does not show the Plane interface introduced by Niri Spatial.

https://github.com/niri-wm/niri/assets/1794388/bce834b0-f205-434e-a027-b373495f9729

Also check out this video from Brodie Robertson that showcases a lot of the niri functionality: [Niri Is My New Favorite Wayland Compositor](https://youtu.be/DeYx2exm04M)

## Project status

Niri Spatial is an experimental, actively developed compositor. The Plane model and its interactions are being refined alongside the inherited Niri compositor foundation. The project is independently maintained; compatibility and hardware coverage may differ from upstream Niri.

### Inherited compositor capabilities

The project retains the Niri foundation's support for multi-monitor layouts, mixed DPI, fractional scaling, floating windows, Xwayland, common wlroots protocols, tablets, touchpads, and touchscreens. Niri itself is not a complete desktop environment: a bar, launcher, notification daemon, lock screen, wallpaper tool, and portal implementation are typically provided separately.

## Upstream project and credits

Niri Spatial is built on [Niri](https://github.com/niri-wm/niri), created by **Ivan Molodetskikh (YaLTeR)**. The compositor architecture, rendering pipeline, Wayland protocol support, and parts of the documentation originate from the upstream project. Existing copyright and license notices are retained.

Niri Spatial is independently maintained by the `niri-spatial` organization. It is not an official Niri release and is not endorsed by the upstream project.

## Niri foundation media

These resources cover the upstream Niri compositor and its development. They are not demonstrations of Niri Spatial's Plane interface.

[Niri: Making a Wayland compositor in Rust](https://youtu.be/Kmz8ODolnDg?list=PLRdS-n5seLRqrmWDQY4KDqtRMfIwU0U3T) · *December 2024*

A talk about the architecture and development of the upstream Niri compositor, including randomized property testing and profiling.

[An interview with Ivan, the developer behind Niri](https://www.trommelspeicher.de/podcast/special_the_developer_behind_niri) · *June 2025*

An interview with Ivan Molodetskikh about Niri's development and history.

[A tour of the niri scrolling-tiling Wayland compositor](https://lwn.net/Articles/1025866/) · *July 2025*

An overview and introduction to the upstream Niri compositor.

## Contributing

Bug reports and feature proposals specific to Planes, Z-axis navigation, workspace alignment, or Niri Spatial regressions belong in this repository's [Issues](https://github.com/niri-spatial/depth-workspaces/issues). For problems that also occur in upstream Niri without the spatial changes, check the [upstream issue tracker](https://github.com/niri-wm/niri/issues).

Code contributions should include focused changes, regression tests where practical, and a description of how the change was tested. See [CONTRIBUTING.md](CONTRIBUTING.md) for the development workflow.

## Niri's inspiration

The upstream Niri project is heavily inspired by [PaperWM] which implements scrollable tiling on top of GNOME Shell.

One of the reasons that prompted me to try writing my own compositor is being able to properly separate the monitors.
Being a GNOME Shell extension, PaperWM has to work against Shell's global window coordinate space to prevent windows from overflowing.

## Tile Scrollably Elsewhere

Here are some other projects which implement a similar workflow:

- [PaperWM]: scrollable tiling on top of GNOME Shell.
- [karousel]: scrollable tiling on top of KDE.
- [scroll](https://github.com/dawsers/scroll) and [papersway]: scrollable tiling on top of sway/i3.
- Hyprland has a built-in [scrolling layout](https://wiki.hypr.land/Configuring/Scrolling-Layout/).
- [Paneru] and [PaperWM.spoon]: scrollable tiling on top of macOS.

## Community

For questions about the inherited Niri foundation, the upstream community is available on [Matrix](https://matrix.to/#/#niri:matrix.org) and [Discord](https://discord.gg/vT8Sfjy7sx). These are upstream Niri community spaces, not dedicated Niri Spatial support channels. For Plane-specific bugs and requests, use this repository's [Issues](https://github.com/niri-spatial/depth-workspaces/issues).

## License

Niri Spatial is licensed under **GPL-3.0-or-later**. See [LICENSE](LICENSE) for the full license text. Copyright and license notices from the upstream Niri project and other contributors must be preserved.


[PaperWM]: https://github.com/paperwm/PaperWM
[waybar]: https://github.com/Alexays/Waybar
[fuzzel]: https://codeberg.org/dnkl/fuzzel
[awesome-niri]: https://github.com/niri-wm/awesome-niri
[karousel]: https://github.com/peterfajdiga/karousel
[papersway]: https://spwhitton.name/tech/code/papersway/
[Paneru]: https://github.com/karinushka/paneru
[PaperWM.spoon]: https://github.com/mogenson/PaperWM.spoon
[Matrix channel]: https://matrix.to/#/#niri:matrix.org
[OpenTabletDriver]: https://opentabletdriver.net/
[DankMaterialShell]: https://danklinux.com/
[Noctalia]: https://noctalia.dev/
