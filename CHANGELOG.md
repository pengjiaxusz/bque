# Changelog

## [0.5.0](https://github.com/pengjiaxusz/bque/compare/v0.4.0...v0.5.0) (2026-12-10)


### Features

* **governor:** cross-platform real memory pressure guard and tiered buffering ([#63](https://github.com/pengjiaxusz/bque/issues/63)) ([a9b1256](https://github.com/pengjiaxusz/bque/commit/a9b1256aa1d3a9dd2174bf5ca513c1e0130e7823))


### Performance Improvements

* **ci:** compact CI and Dagu build/test output while preserving errors and warnings ([#57](https://github.com/pengjiaxusz/bque/issues/57)) ([52c78cb](https://github.com/pengjiaxusz/bque/commit/52c78cb08d87ee5cdf6fa82051df3d97eb744b5f))

## [0.4.0](https://github.com/pengjiaxusz/bque/compare/bque-v0.3.2...bque-v0.4.0) (2026-12-07)


### ⚠ BREAKING CHANGES

* **ci:** migrate test runner to mandatory cargo-nextest ([#20](https://github.com/pengjiaxusz/bque/issues/20))

### Features

* **ci:** migrate test runner to mandatory cargo-nextest ([#20](https://github.com/pengjiaxusz/bque/issues/20)) ([b650907](https://github.com/pengjiaxusz/bque/commit/b65090743257245b9e2912921268593785298a63)), closes [#19](https://github.com/pengjiaxusz/bque/issues/19)
* **cli:** add bque update command and periodic background update notification ([9d221d7](https://github.com/pengjiaxusz/bque/commit/9d221d7ab3c5dbd12b29b1cde83eae0a15ab6daa))
* **cli:** add budget/watchdog flags, multi-task dashboard, docs, and tests ([#8](https://github.com/pengjiaxusz/bque/issues/8)) ([7ed2ad1](https://github.com/pengjiaxusz/bque/commit/7ed2ad176535842e9d508d9653e387561d7e4325))
* **cli:** add live in-place queue status widget and semantic ANSI color themes ([01824a8](https://github.com/pengjiaxusz/bque/commit/01824a800d487432e34e72e04a0788f182dd6b66))
* **cli:** add probe subcommand and run preflight resource guard ([782d953](https://github.com/pengjiaxusz/bque/commit/782d9530c01119b7f4862cb33ffd357c70a3e8b2))
* **cli:** show the working directory and command of every queued task ([c5810a6](https://github.com/pengjiaxusz/bque/commit/c5810a644818e069015d954eff6dd8e3a94921cc))
* **cli:** support native reentrancy bypass and flexible command args ([dd123da](https://github.com/pengjiaxusz/bque/commit/dd123da2808896fddf1aa31e5dec662d5423bd67))
* **governor/state:** fix cross-scope backfill HoL blocking and add memory-aware admission ([#49](https://github.com/pengjiaxusz/bque/issues/49)) ([#52](https://github.com/pengjiaxusz/bque/issues/52)) ([497ecda](https://github.com/pengjiaxusz/bque/commit/497ecda51c393adf9be071fa4f5519c6cf6fd030))
* **governor:** add host memory pressure watchdog and per-task memory cap ([#39](https://github.com/pengjiaxusz/bque/issues/39)) ([bdd7a34](https://github.com/pengjiaxusz/bque/commit/bdd7a347bec98dd21d7bbe3c860aaeb3a4d69855))
* **job:** add cross-platform CPU sampling and RAII freeze guard ([#5](https://github.com/pengjiaxusz/bque/issues/5)) ([9270247](https://github.com/pengjiaxusz/bque/commit/9270247044c2117ffadeed6d041247873af1a19d))
* **main:** add Linux platform support and cross-platform tests ([9ca9814](https://github.com/pengjiaxusz/bque/commit/9ca98148e6dfaa9b3e54888332fe3f845893f864))
* **main:** initial release of bque - universal build queue and benchmark governor ([183b7e6](https://github.com/pengjiaxusz/bque/commit/183b7e645bb381a1782ed79a8a9bc095869c701c))
* **main:** scale default weight by host capacity and auto-scope by repo/target ([f8670c5](https://github.com/pengjiaxusz/bque/commit/f8670c548469af7b7ab5846019a1241b27c64de1))
* **runner:** add budget admission, yielding, watchdogs, and real pause freeze ([#6](https://github.com/pengjiaxusz/bque/issues/6)) ([e29007b](https://github.com/pengjiaxusz/bque/commit/e29007be03b42af1cec4c7bbbebf2c0b96536016))
* **runner:** add one-liner installer and fallback detection in bque-runner ([02ccab2](https://github.com/pengjiaxusz/bque/commit/02ccab2bd6ddefbcfcc1d1d8f9f1cfb00c4bf6f3))
* **runner:** budget-based work-conserving scheduler, yielding, and watchdogs ([edc9d8a](https://github.com/pengjiaxusz/bque/commit/edc9d8ab55cbb1ce66718d376b82721023d31dd8))
* **runner:** enable default 300s stall timeout with observer and freeze exemptions ([151a7bf](https://github.com/pengjiaxusz/bque/commit/151a7bfb179f24f7b7e05c15a0eb5e909f47ec88))
* **runner:** enable default 300s stall timeout with observer and freeze exemptions ([#11](https://github.com/pengjiaxusz/bque/issues/11)) ([2ba50a2](https://github.com/pengjiaxusz/bque/commit/2ba50a26c51d23cd8891b7e0cb700646d465fce5))
* **runner:** resolve Windows PATHEXT executables for bare commands ([531b788](https://github.com/pengjiaxusz/bque/commit/531b7881a4dc8ca320a43d195e77929e3d40b68e))
* **runner:** update skill and usage matrix to route via bque-runner ([8c9dc10](https://github.com/pengjiaxusz/bque/commit/8c9dc1018af574775e657eba0f0820c46bec0ab3))
* **scheduler:** adaptive default concurrency and auto repo/target scope ([40b06e6](https://github.com/pengjiaxusz/bque/commit/40b06e6c5727e116d07ff1ff1bbf2b822c90f131))
* **state:** add per-task storage, budget accounting, and orphan unfreeze ([#4](https://github.com/pengjiaxusz/bque/issues/4)) ([7b6aea5](https://github.com/pengjiaxusz/bque/commit/7b6aea5c4828880f7115580bbfec1be80055cf1f))


### Bug Fixes

* **agent:** fix recursive nested branch inflation caused by disambiguated short ref names ([1356a02](https://github.com/pengjiaxusz/bque/commit/1356a021e6343f8c23e3fe6270bb414003e63bfd))
* **agent:** prevent branch reset when diverged and add skip to continue-sync ([9195955](https://github.com/pengjiaxusz/bque/commit/91959554c255a6ccfdf9da7ad287549c35d39a48))
* **cli:** remove aliases and unused gate recipe from justfile and update bque skill ([1ee00ea](https://github.com/pengjiaxusz/bque/commit/1ee00eaf9a9e7cdf1ae31e4cd8e515ee09f3cb67))
* **cli:** support updating existing installations and fix powershell 5.1 encoding ([c4ffc2c](https://github.com/pengjiaxusz/bque/commit/c4ffc2c9829c32a200b719a9f1f1838b5b326552))
* **cli:** use array args and isolate stdin in curl download ([967744b](https://github.com/pengjiaxusz/bque/commit/967744b0f1de1746216a2f6f6691ff6e609286d5))
* **governor:** default to below-normal priority and tune contention thresholds ([#44](https://github.com/pengjiaxusz/bque/issues/44)) ([#45](https://github.com/pengjiaxusz/bque/issues/45)) ([0f00454](https://github.com/pengjiaxusz/bque/commit/0f004541f0155e98d0d4f973c79d819781568cd8))
* **governor:** subtract active bque CPU and share cap on oversubscription ([#7](https://github.com/pengjiaxusz/bque/issues/7)) ([7997f4f](https://github.com/pengjiaxusz/bque/commit/7997f4fe71e5fc904a4b5be284be95e3a76b2733))
* **job:** opt out of Windows 11 EcoQoS for non-idle priorities ([#46](https://github.com/pengjiaxusz/bque/issues/46)) ([#47](https://github.com/pengjiaxusz/bque/issues/47)) ([b0f7d56](https://github.com/pengjiaxusz/bque/commit/b0f7d563bd8014356afe26cf14a9a4f3a7787081))
* **runner:** resolve PATHEXT extensions on Windows for cmd and bat scripts ([63924c9](https://github.com/pengjiaxusz/bque/commit/63924c90a58989a5615f0a331701973e3eea9e02))
* **state:** reap stale queue records by process identity and heartbeat ([72dfdef](https://github.com/pengjiaxusz/bque/commit/72dfdef854c8f3648bc8877bf0678fe80d0e6151))
