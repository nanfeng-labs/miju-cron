# Changelog

## [Unreleased]

## [0.4.2](https://github.com/nanfeng-labs/miju-cron/releases/tag/v0.4.2)

- bump: to v0.4.2 ([#38](https://github.com/nanfeng-labs/miju-cron/pull/38))

### Fixes

- Harden DST fall-back handling across `cron` and `EnglishRoutine` schedules using a bounded 24-hour fold scan, enforce strict monotonicity in `CronScheduler::poll_next`, cap monotonic delay slices at 60 seconds with reset on earlier wall-clock deadlines, clear prior interval in `TimeUnitBuilder::minute`, and clean up `ScheduleBuilder` `Display` formatting. ([#37](https://github.com/nanfeng-labs/miju-cron/pull/37))

### Dependencies

- Require `miju-core` 0.4.2 (and `miju` / `miju-file-storage` 0.4.2 in tests and examples), picking up the 0.4.2 core, middleware, codec, and file-storage fixes, and record `0.4.1 -> 0.4.2` `cargo-vet` delta audits.

## [0.4.1](https://github.com/nanfeng-labs/miju-cron/releases/tag/v0.4.1)

- bump: to v0.4.1 ([#36](https://github.com/nanfeng-labs/miju-cron/pull/36))

### Dependencies

- Require `miju-core` 0.4.1 (and `miju` / `miju-file-storage` 0.4.1 in tests and examples), picking up the 0.4.1 sink, pipe, `Shared`, destructor-panic containment, and file-storage fixes, and record `0.4.0 -> 0.4.1` `cargo-vet` delta audits.

## [0.4.0](https://github.com/nanfeng-labs/miju-cron/releases/tag/v0.4.0)

- bump: to v0.4.0 ([#35](https://github.com/nanfeng-labs/miju-cron/pull/35))

### Upgrading to v0.4.0

Update `miju-cron` and the miju crates used by your application to `0.4.0` together.

#### miju integration

The scheduler now depends on `miju-core` 0.4.0. Applications that pass scheduler tasks to miju Workers or file-storage backends must use the 0.4 ecosystem so that task and backend types match.

### Fixes

- Keep schedules running across clock and DST changes in the fluent builder. ([#32](https://github.com/nanfeng-labs/miju-cron/pull/32))

### Breaking Changes

- Require `miju-core` 0.4.0; scheduler integration types are no longer interchangeable with those from `miju-core` 0.3.x.

### Dependencies and maintenance

- fix(ci): handle Dependabot updates ([#31](https://github.com/nanfeng-labs/miju-cron/pull/31))
- deps: bump tokio from 1.54.1 to 1.55.0 ([#29](https://github.com/nanfeng-labs/miju-cron/pull/29)) ([#33](https://github.com/nanfeng-labs/miju-cron/pull/33))
- deps: bump thiserror from 2.0.21 to 2.0.24 ([#34](https://github.com/nanfeng-labs/miju-cron/pull/34))
- deps: bump tracing from 0.1.44 to 0.1.45 ([#30](https://github.com/nanfeng-labs/miju-cron/pull/30))
- deps: bump chrono from 0.4.45 to 0.4.46 ([#28](https://github.com/nanfeng-labs/miju-cron/pull/28))
- fix(deps): update Serde to 1.0.230 and serde\_json to 1.0.157 ([#27](https://github.com/nanfeng-labs/miju-cron/pull/27))
- deps: update pin-project-lite to 0.2.19 ([#26](https://github.com/nanfeng-labs/miju-cron/pull/26))
- ci: exempt two Chrono maintenance advisories ([#25](https://github.com/nanfeng-labs/miju-cron/pull/25))

## [0.3.0](https://github.com/nanfeng-labs/miju-cron/releases/tag/v0.3.0)

- bump: to v0.3.0 ([#24](https://github.com/nanfeng-labs/miju-cron/pull/24))

### Upgrading to v0.3.0

Update `miju-cron` and the miju crates used by your application to `0.3.0` together, then check custom schedules.

#### miju integration

The scheduler now depends on `miju-core` 0.3.0. Applications that pass scheduler tasks to miju Workers or file-storage backends must use the 0.3 ecosystem so that task and backend types match.

#### Custom schedules

`Schedule::next_tick(&mut self, tz)` is replaced by `next_after(&self, after, tz)`, which returns the first tick strictly after `after`. `CronScheduler` now keeps the cursor, so implementations no longer track their own position or read the current time. The bundled cron, English, Jiff and builder adapters are updated; `builder::ScheduleIterator` no longer carries a current tick.

#### Scheduling behavior

- A tick is never produced twice, and a timer that fires before the wall clock reaches its tick waits again instead of firing early.
- `MissedTickPolicy::Once` (default) keeps the previous behavior: when several ticks are due, deliver the earliest and continue from the current time. `MissedTickPolicy::CatchUp` delivers every due tick.
- `resume_after(&tick)` continues from a stored tick instead of the current time.
- `with_name(..)` gives each tick a deterministic task ID and the idempotency key `"{name}@{timestamp}"`. Unnamed schedulers keep random ULIDs.
- Cloning or changing the timezone keeps the cursor, name and policy.

#### PR breakdown

- feat(scheduler)!: own the schedule cursor on miju 0.3 ([#22](https://github.com/nanfeng-labs/miju-cron/pull/22))
- ci: append full changelog links to releases ([#23](https://github.com/nanfeng-labs/miju-cron/pull/23))

### Breaking Changes

- Require `miju-core` 0.3.0; scheduler integration types are no longer interchangeable with those from miju-core 0.2.x.
- `Schedule::next_tick` is replaced by `Schedule::next_after`; custom schedules must be updated.

## [0.2.1](https://github.com/nanfeng-labs/miju-cron/releases/tag/v0.2.1)

- bump: to v0.2.1 ([#21](https://github.com/nanfeng-labs/miju-cron/pull/21))

### Changed

- Require `miju-core` 0.2.1 and use miju 0.2.1 in integration examples and tests.
  Scheduler APIs and behavior are unchanged.

- deps: require miju 0.2.1 ([#20](https://github.com/nanfeng-labs/miju-cron/pull/20))
- ci(dependabot): preserve the Rust 1.89.0 MSRV ([#19](https://github.com/nanfeng-labs/miju-cron/pull/19))
- ci(dependabot): enable weekly dependency updates ([#17](https://github.com/nanfeng-labs/miju-cron/pull/17))

## [0.2.0](https://github.com/nanfeng-labs/miju-cron/releases/tag/v0.2.0)

- bump: to v0.2.0 ([#16](https://github.com/nanfeng-labs/miju-cron/pull/16))

### Upgrading to v0.2.0

Update `miju-cron` and the miju crates used by your application to `0.2.0` together.

#### miju integration

The scheduler now depends on `miju-core` 0.2.0. Applications that pass scheduler tasks to miju Workers or file-storage backends must use the 0.2 ecosystem so that task and backend types match.

#### PR breakdown

- docs: fix README links and improve reading flow ([#15](https://github.com/nanfeng-labs/miju-cron/pull/15))
- docs(readme): explain scheduler architecture and tick lifecycle ([#14](https://github.com/nanfeng-labs/miju-cron/pull/14))
- fix: harden config decoding and English schedules ([#13](https://github.com/nanfeng-labs/miju-cron/pull/13))
- docs(readme): improve spacing and remove redundant MSRV prose ([#12](https://github.com/nanfeng-labs/miju-cron/pull/12))
- fix(examples): inject data into custom schedule worker ([#11](https://github.com/nanfeng-labs/miju-cron/pull/11))
- fix(scheduler): deliver overdue ticks under backpressure ([#10](https://github.com/nanfeng-labs/miju-cron/pull/10))

### Breaking Changes

- Require `miju-core` 0.2.0; scheduler integration types are no longer interchangeable with those from miju-core 0.1.x.

## [0.1.1](https://github.com/nanfeng-labs/miju-cron/releases/tag/v0.1.1)

- bump: to v0.1.1 ([#9](https://github.com/nanfeng-labs/miju-cron/pull/9))

### Scheduling

- Provide typed recurring tasks, cron and English expressions, a fluent builder, Jiff integration, custom schedules, and direct tick streams ([#2](https://github.com/nanfeng-labs/miju-cron/pull/2)).
- Respect builder timezones and intervals, infer weekly scheduling from weekday selectors, and reject invalid times and date overflow ([#6](https://github.com/nanfeng-labs/miju-cron/pull/6)).
- Return `InvalidTimestamp` instead of panicking for timestamps outside the platform range ([#3](https://github.com/nanfeng-labs/miju-cron/pull/3)).

### Integration and documentation

- Require the miju 0.1.1 ecosystem, allowing Workers to finish after finite schedules are exhausted; document exact-version temporary dependency-vetting exemptions ([#7](https://github.com/nanfeng-labs/miju-cron/pull/7)).
- Add English and Chinese guides, header artwork, and social preview assets ([#4](https://github.com/nanfeng-labs/miju-cron/pull/4), [#5](https://github.com/nanfeng-labs/miju-cron/pull/5)). Expand the guides with scheduling, middleware, backend composition, and custom-schedule examples.
- Include the MIT license, reusable CI and supply-chain checks, and tag-triggered crates.io publishing ([#8](https://github.com/nanfeng-labs/miju-cron/pull/8)).
