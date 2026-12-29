# 0.1.1-dev.3 performance and limitations

Test environment: Horizon Nightly a397cae / game 26.4.1, 1280x720 offscreen, render distance 3, 120 FPS cap, seed 17, Ryzen 5 5500 and Radeon RX 7600. Eight-second moving-player sample, 30 entities (ordinary types in vanilla; corresponding mutants in mod tests), 10 villagers, AI enabled. One controlled trial per functional version. Tracked natural entities varied.

| Build | FPS | 1% low | CPU process % | Resident RAM MB | VRAM MB |
|---|---:|---:|---:|---:|---:|
| Vanilla | 120.0 | 110.2 | 1.70 | 564.8 | 182.2 |
| 0.1.0 | 60.1 | 30.1 | 8.54 | 726.1 | 188.3 |
| 0.1.1-dev.2 | 93.4 | 61.8 | 8.55 | 727.9 | 188.3 |
| 0.1.1-dev.3 | 120.0 | 111.9 | 3.20 | 722.1 | 188.2 |

Dev.3 was capped at 120 FPS and showed 62.6% lower CPU utilization than dev.2 in this sample. A separate six-second moving-player sample also reached 120 FPS with 111 FPS 1% low. Model comparisons and attack/death tests passed; 63 native tests passed, one ignored. No graphics or gameplay reduction is intended.

RAM isolation using ordinary mobs: vanilla ~564 MB; same mod data and resources without code 574–582 MB; with no-op WASM 712–715 MB; standalone resource-free no-op 699 MB. These are process resident-memory measurements, not the guest memory budget or VirtualAlloc reserved address space; do not extrapolate a per-mod cost. Upstream [#31207](https://github.com/horizon-rust/horizon/issues/31207) records the reproduction. The size-optimized probe was refused by the shared runtime, so it is not included.

The deep ModelPart JSON limit was independently reproduced: 11 chained parts encode, 12 returns Depth, whereas 16 flat parts encode successfully. Upstream [#31203](https://github.com/horizon-rust/horizon/issues/31203) requests a compatible indexed hierarchy. The current port's workaround composes positive uniform scale and rotation into absolute poses and falls back when that is not possible. Original UVs and cuboid face counts were preserved in the 160 synthetic pose comparisons.

Package validation: native tests, actual runtime launch, skeleton/ranged/shatter and performance regression checks succeeded. The older local packer produced the shared-group WASM but its static checker rejected the previously accepted newer allowed_in_peaceful entity field. The registry's exact checker must still run on this submitted file.