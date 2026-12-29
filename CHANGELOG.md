# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.22.1](https://github.com/achanda/ipnetwork/compare/v0.22.0...v0.22.1) - 2026-12-29

### Other

- Update criterion requirement from 0.5.1 to 0.8.2 ([#231](https://github.com/achanda/ipnetwork/pull/231))

## [0.22.0](https://github.com/achanda/ipnetwork/compare/v0.21.1...v0.22.0) - 2026-12-29

### Other

- Change default branch from 'main' to 'master'
- Reject mismatched address and netmask families ([#238](https://github.com/achanda/ipnetwork/pull/238))
- Compare network addresses in is_subnet_of ([#235](https://github.com/achanda/ipnetwork/pull/235))
- Support double-ended network iteration ([#234](https://github.com/achanda/ipnetwork/pull/234))
- Optimize IP network mask arithmetic ([#232](https://github.com/achanda/ipnetwork/pull/232))
- **Breaking (schemars feature):** Upgrade schemars to 1.0 ([#226](https://github.com/achanda/ipnetwork/pull/226))
- Impl From<Ipv4Addr, Ipv6Addr> for IpNetwork ([#218](https://github.com/achanda/ipnetwork/pull/218))
- Iterator size hints ([#217](https://github.com/achanda/ipnetwork/pull/217))
- Add `ip_mask_to_prefix_checked` ([#214](https://github.com/achanda/ipnetwork/pull/214))
- Add `rust-version` to `Cargo.toml` and set MSRV to 1.80.0 ([#215](https://github.com/achanda/ipnetwork/pull/215))
- Make `IpNetwork::is_ipv4` and `IpNetwork::is_ipv6` const ([#213](https://github.com/achanda/ipnetwork/pull/213))
- Make `IpNetwork::ip` const ([#212](https://github.com/achanda/ipnetwork/pull/212))
- Make `IpNetwork::broadcast` const ([#211](https://github.com/achanda/ipnetwork/pull/211))
- Make `IpNetwork::network` const ([#210](https://github.com/achanda/ipnetwork/pull/210))
- Make `IpNetwork::prefix` const ([#209](https://github.com/achanda/ipnetwork/pull/209))
- Make `IpNetwork::contains` const ([#208](https://github.com/achanda/ipnetwork/pull/208))
- Make `IpNetwork::mask` const ([#207](https://github.com/achanda/ipnetwork/pull/207))

## [0.21.1](https://github.com/achanda/ipnetwork/compare/v0.21.0...v0.21.1) - 2025-01-07

### Other

- Fix for 0::/0 network ([#205](https://github.com/achanda/ipnetwork/pull/205))

## [0.21.0](https://github.com/achanda/ipnetwork/compare/v0.20.0...v0.21.0) - 2025-01-06

### Fixed

- fix for 0.0.0.0/0 network ([#199](https://github.com/achanda/ipnetwork/pull/199))
- *(deps)* update rust crate serde to 1.0.200 (#196)
- *(deps)* update rust crate serde to 1.0.199 (#194)
- use associated constants (#191)

### Other

- Update .gitignore
- Update publish.yml
- Update publish.yml
- Replace `Ipv{4,6}Network::new_unchecked` with `Ipv{4,6}Network::new_checked` ([#203](https://github.com/achanda/ipnetwork/pull/203))
- Make the serde feature opt-in instead of opt-out ([#200](https://github.com/achanda/ipnetwork/pull/200))
- Fix typo ([#198](https://github.com/achanda/ipnetwork/pull/198))
- Update publish.yml ([#195](https://github.com/achanda/ipnetwork/pull/195))
- *(deps)* update rust crate serde_json to 1.0.116 (#193)
- setup release plz (#192)
- Update Rust crate criterion to 0.5.1 ([#172](https://github.com/achanda/ipnetwork/pull/172))
- Update actions/checkout action to v4 ([#182](https://github.com/achanda/ipnetwork/pull/182))
- rewrite core ipv6 methods to operate on u128s  (#187)
- move to dtolnay/rust-toolchain and run clippy (#189)
- Hash implementation to match PartialEq (#186)
- Update Rust crate schemars to 0.8.17 ([#184](https://github.com/achanda/ipnetwork/pull/184))
- Add const unsafe `new_unchecked` to `Ipv4Network` & `Ipv6Network` ([#185](https://github.com/achanda/ipnetwork/pull/185))
- Update Rust crate schemars to 0.8.15 ([#183](https://github.com/achanda/ipnetwork/pull/183))
- Update Rust crate schemars to 0.8.13 ([#181](https://github.com/achanda/ipnetwork/pull/181))
- Add `Ipv6Network::nth` to get the nth address (take two) ([#176](https://github.com/achanda/ipnetwork/pull/176))
- Added needed traits to `NetworkSize` ([#175](https://github.com/achanda/ipnetwork/pull/175))
- Update criterion requirement from 0.4.0 to 0.5.0
- Update katyo/publish-crates action to v2
- Update actions/checkout action to v3
- Update Rust crate schemars to 0.8.12
- Add renovate.json
- Replace assert_eq with assert for bool comparison
- Use cargo clippy --fix to autofix code
- Add a reference where missing
- Cleanup mask for Ipv4Addr
- Shrink the enumerate call on mask
- Cleanup both size functions
- Simplify FromStr for Ipv6Network
- Make parse_prefix more idiomatic
- Update criterion requirement from 0.3.4 to 0.4.0 ([#162](https://github.com/achanda/ipnetwork/pull/162))
- Update does-it-json requirement from 0.0.3 to 0.0.4 ([#161](https://github.com/achanda/ipnetwork/pull/161))
