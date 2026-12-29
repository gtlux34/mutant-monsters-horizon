# Mutant Monsters - Horizon (unofficial)

Development port of [Mutant Monsters 26.4.2](https://github.com/Fuzss/mutant-monsters) to Horizon Nightly `a397cae` / Minecraft 26.4.1. This is an independent, unofficial project, not the original mod or an official Horizon release.

**Status:** development candidate, not a finished release. Six main mutants, Creeper Minion, minion egg, Endersoul clones/fragments, skeleton parts, projectiles and core items have Rust/SDK implementations. Previous isolated game builds verified many original models and principal attacks. Desktop smoke tests confirmed all seven spawn eggs, Chemical X conversion, the 22-item creative page, and Spider Pig feeding, saddle and mounted movement. Brewing completion, charged jump, controller/LAN, natural spawn rates and save/reload remain under validation. Fifty unit tests pass and the exact official Horizon WASM packer produced and statically checked a candidate; this does not establish gameplay, visual or multiplayer parity.

| Feature | State |
| --- | --- |
| Zombie, Creeper, Skeleton, Enderman, Snow Golem, Spider Pig | Original-model adaptations and combat; earlier isolated game tests, further comparison required |
| Chemical X and seven spawn eggs | Actual desktop smoke passed; brewing completion, shard, tracker and spawn rates still require testing |
| Spider Pig mount/steering/breeding and Creeper Servo fuse | Implemented, runtime validation pending |
| Shoulder riding, white fuse overlay, original vanilla conversion advancement | Incomplete or SDK-limited; see development issues |
| Resource and model caching | Original geometry with fallback; actual performance benchmark pending |

## Build and test

Use the SDK pinned in `Cargo.toml` and the corresponding [Horizon source](https://github.com/horizon-rust/horizon/tree/a397caeaceaf33013856fcc42e439022effa5edb). The official `cargo-horizon-mod` tool uses Rust `1.99.1` for the WASM group on this pin. Build with the genuine shared-group packer rather than a standalone `cargo build --target wasm32-unknown-unknown`.

```sh
cargo test --lib --locked
cargo horizon-mod build --wasm
python scripts/fix-brewing-package.py target/horizon-mod/mutantmonsters.hmod target/horizon-mod/mutantmonsters-0.1.0.hmod
cargo horizon-mod check target/horizon-mod/mutantmonsters-0.1.0.hmod
```

The isolated test scripts take a legal local Minecraft installation and the independently acquired upstream JAR. See `docs/RUNTIME_VALIDATION.md` and `docs/ISSUES.md` for the test plan and development issues. Never run development tests on an existing survival save.

## Assets and licensing

The code is AGPL-3.0-or-later. The original mod's images, models, sounds and other separately licensed art remain the property of their respective rightsholders; the external JAR manifest identifies the required original release and checksum. No original JAR, protected PNG or OGG asset is bundled in this project's package. The original green flask icon in this port was drawn for this project. Players must supply their own original JAR through Horizon's supported external-resource mechanism; do not redistribute extracted art.

See `LICENSE`, `NOTICE` and `docs/UPSTREAM-ASSET-LICENSE.txt` for attribution and the original asset-license notice.
