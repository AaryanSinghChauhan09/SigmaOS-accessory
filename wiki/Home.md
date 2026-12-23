# SigmaOS-accessory

Accessory component for SigmaOS

## Overview

`SigmaOS-accessory` — USB/HID accessory device inventory. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-accessory` provides USB/HID accessory device inventory used by Debian-track hardware flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-accessory`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] accessory interoperates with Debian `udev`/`hidraw` hardware stack on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian `udev` stable releases and backport safe accessory-inventory semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every accessory command vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run accessory tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible accessory-fixture output for deterministic hardware testing.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
