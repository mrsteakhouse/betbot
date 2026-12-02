# Changelog

## [0.5.0](https://github.com/mrsteakhouse/betbot/compare/v0.4.0...v0.5.0) (2026-12-02)


### Features

* **kicktipp:** log in with a browser cookie from the tenant Secret ([#21](https://github.com/mrsteakhouse/betbot/issues/21)) ([dd619ef](https://github.com/mrsteakhouse/betbot/commit/dd619efbd2a93597f0c1f952ca2581a6b2ecdfd5))


### Bug Fixes

* **deps:** bump cookie and url for RUSTSEC advisories ([#19](https://github.com/mrsteakhouse/betbot/issues/19)) ([b97adc3](https://github.com/mrsteakhouse/betbot/commit/b97adc33388e0992962834f00e4f2e8e11c3de8d))
* **kicktipp:** report the login CAPTCHA instead of wrong credentials ([#20](https://github.com/mrsteakhouse/betbot/issues/20)) ([a24cda4](https://github.com/mrsteakhouse/betbot/commit/a24cda4a35bd6b8268754d0706eaa8b5c5b4e8e7))

## [0.4.0](https://github.com/mrsteakhouse/betbot/compare/v0.3.0...v0.4.0) (2026-11-17)


### Features

* **chart:** harden pod with user namespace, dedicated ServiceAccount, no service links and tighter resource limits ([#14](https://github.com/mrsteakhouse/betbot/issues/14)) ([86d72ba](https://github.com/mrsteakhouse/betbot/commit/86d72ba3ad60102fac7a6a776af74e72a32226ef))
* dry run recomputes already tipped matches and shows the previous tip ([#13](https://github.com/mrsteakhouse/betbot/issues/13)) ([2a829f9](https://github.com/mrsteakhouse/betbot/commit/2a829f9cca27d9c011f3247844c46e0a7f7cba24))
* notifications via shoutrrr-style notifier URLs ([#10](https://github.com/mrsteakhouse/betbot/issues/10)) ([103661e](https://github.com/mrsteakhouse/betbot/commit/103661e2badc0791a5185cc10bdbfd50445a9064))
* per-tenant tip variation via seed and tolerance ([#11](https://github.com/mrsteakhouse/betbot/issues/11)) ([866f012](https://github.com/mrsteakhouse/betbot/commit/866f012e26cc0952e0dc75b085d93d920422cddd))
* print a table of the computed tips on stdout in dry runs ([#12](https://github.com/mrsteakhouse/betbot/issues/12)) ([651e6f9](https://github.com/mrsteakhouse/betbot/commit/651e6f991d83d42b781c54841c7b7f9c87f73181))


### Performance Improvements

* read only the tip window's matchdays as history for matchday-scoped rules ([#7](https://github.com/mrsteakhouse/betbot/issues/7)) ([cae708a](https://github.com/mrsteakhouse/betbot/commit/cae708a8a1b9f9b4a143eb7890970b08dbe49b92))

## [0.3.0](https://github.com/mrsteakhouse/betbot/compare/v0.2.0...v0.3.0) (2026-11-16)


### Features

* bump version to 0.3.0 ([9b1c336](https://github.com/mrsteakhouse/betbot/commit/9b1c336a5a0ff6f7375a193dddffc442a40c3856))
