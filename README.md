# Mutant Monsters - Horizon (unofficial)

Development port of [Mutant Monsters 26.4.2](https://github.com/Fuzss/mutant-monsters) to Horizon Nightly `a397cae` / Minecraft 26.4.1. This is an independent, unofficial project.

**Latest development preview: 0.1.1-dev.3.** Six main mutants, Creeper Minion, minion egg, Endersoul clones/fragments, skeleton parts, projectiles and core items have Rust/SDK implementations. This is not a finished port; use a new test world.

## Changes since 0.1.0

- Retain immutable geometry for the original animated models; the skeleton and crossbow now use a shallow indexed-style retained model and send poses rather than geometry each frame. The previous renderer remains a fallback.
- Avoid repeated target searches during Mutant Enderman death, including the empty-target case; retain death effects and drops.
- Improve Spider Pig saddle and Enderman model rendering; refine Portuguese tracker layout.
- 63 native tests passed (one ignored timing proxy). Isolated game checks confirmed skeleton ranged attacks, leap, death shatter, visual poses, persistence and earlier gameplay regressions.

## Performance

In a short, isolated 1280x720, render-distance-3 moving-player test with 30 mutants and 10 villagers, the published 0.1.0 reached 60 FPS (30 FPS 1% low); dev.3 reached the 120 FPS cap (112 FPS 1% low), with process CPU usage 8.54% to 3.20% on a Ryzen 5 5500. This is a scene-specific measurement, not a general FPS guarantee. The WASM fixed-memory cost remains under investigation.

See [performance and API notes](docs/PERFORMANCE_DEV3.md). Known upstream gaps: [hurt overlay #30997](https://github.com/horizon-rust/horizon/issues/30997), [deep retained models #31203](https://github.com/horizon-rust/horizon/issues/31203), [WASM memory #31207](https://github.com/horizon-rust/horizon/issues/31207). Shoulder riding, exact underwater projectile behavior, multiplayer/controller and full natural spawn statistics remain incomplete or unvalidated.

## Build and test

Use the SDK pinned in Cargo.toml and the corresponding [Horizon source](https://github.com/horizon-rust/horizon/tree/a397caeaceaf33013856fcc42e439022effa5edb). Rust 1.99.1 is pinned for the shared WASM group. Use the genuine shared-group packer; a standalone wasm32 Cargo build is not a compatible group member.

~~~sh
cargo test --lib --locked
cargo horizon-mod build --wasm
python scripts/fix-brewing-package.py target/horizon-mod/mutantmonsters.hmod target/horizon-mod/mutantmonsters-0.1.1-dev.3.hmod
cargo horizon-mod check target/horizon-mod/mutantmonsters-0.1.1-dev.3.hmod
~~~

The isolated test scripts require your own legal Minecraft installation and independently acquired upstream JAR. Never run development tests on an existing survival save.

## Assets and licensing

Code is AGPL-3.0-or-later. The original mod's images, models, sounds and other separately licensed artwork remain the property of their respective rightsholders. The external JAR manifest identifies the required original release and checksum. No original JAR or protected original PNG/OGG asset is bundled. The green flask icon was created for this project. Players must obtain the original JAR through Horizon's supported external-resource mechanism; do not redistribute extracted artwork.

See LICENSE, NOTICE and docs/UPSTREAM-ASSET-LICENSE.txt for attribution and the original asset-license notice.