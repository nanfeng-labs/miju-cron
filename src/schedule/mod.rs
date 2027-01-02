use crate::Tick;

/// Builder for creating schedules via a fluent API
#[cfg(feature = "builder")]
pub mod builder;

/// Schedule using the `cron` crate
#[cfg(feature = "cron")]
pub mod cron;

/// Schedule using `english-to-cron` crate
#[cfg(feature = "english")]
pub mod english;

/// Schedule using the `jiff_cron` crate
#[cfg(feature = "jiff")]
pub mod jiff;

/// A trait representing a schedule that can compute the next tick.
///
/// Schedules are stateless: [`CronScheduler`](crate::CronScheduler) keeps the
/// cursor and asks for the first tick after the last one it delivered, so the
/// same tick is never produced twice even if the wall clock moves backwards.
pub trait Schedule<Tz> {
    /// Returns the first tick strictly after `after`, or `None` if there are no more ticks.
    fn next_after(&self, after: &Tick<Tz>, tz: &Tz) -> Option<Tick<Tz>>;
}

#[cfg(any(feature = "cron", feature = "english"))]
pub(super) fn next_cron_after<Tz: chrono::TimeZone>(
    schedule: &::cron::Schedule,
    after: &Tick<Tz>,
    timezone: &Tz,
) -> Option<Tick<Tz>> {
    use chrono::{Offset, TimeZone, Utc};

    let after_ts = i64::try_from(after.get_timestamp()).ok()?;
    let after_dt = Utc
        .timestamp_opt(after_ts, 0)
        .single()?
        .with_timezone(timezone);
    let after_offset = after_dt.offset().fix().local_minus_utc();

    let candidate = schedule
        .after(&after_dt)
        .find(|dt| dt.timestamp() > after_ts)?;
    let mut best_ts = candidate.timestamp();

    // During a DST fall-back fold (e.g., 01:xx EDT -> 01:xx EST or Lord Howe 01:30+11 -> 01:30+10:30),
    // `cron::Schedule::after` can skip the second occurrence of the repeated local hour — even when
    // the returned `candidate` is a year later with the same offset. Scan a bounded 24-hour horizon
    // in 15-minute steps so we never cross a spring-forward + fall-back cycle, then bisect the exact
    // fold transition second inside that single step.
    let horizon = after_ts.saturating_add(24 * 3600).min(best_ts);
    let mut prev = after_ts;
    let mut fold_hi = None;
    let mut probe = after_ts.saturating_add(15 * 60).min(horizon);
    while prev < horizon {
        let probe_dt = Utc
            .timestamp_opt(probe, 0)
            .single()?
            .with_timezone(timezone);
        if probe_dt.offset().fix().local_minus_utc() < after_offset {
            fold_hi = Some((prev, probe));
            break;
        }
        prev = probe;
        if probe == horizon {
            break;
        }
        probe = probe.saturating_add(15 * 60).min(horizon);
    }

    if let Some((mut lo, mut hi)) = fold_hi {
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            let mid_dt = Utc.timestamp_opt(mid, 0).single()?.with_timezone(timezone);
            if mid_dt.offset().fix().local_minus_utc() < after_offset {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        let fold_dt = Utc.timestamp_opt(hi, 0).single()?.with_timezone(timezone);
        if schedule.includes(fold_dt.clone()) && hi > after_ts && hi < best_ts {
            best_ts = hi;
        } else if let Some(fold_next) = schedule
            .after(&fold_dt)
            .find(|dt| dt.timestamp() > after_ts)
            && fold_next.timestamp() < best_ts
        {
            best_ts = fold_next.timestamp();
        }
    }

    u64::try_from(best_ts).ok().map(Tick::new)
}

#[cfg(all(test, feature = "cron"))]
mod tests {
    use std::{str::FromStr, time::Duration};

    use cron::Schedule;
    use futures_util::{SinkExt, stream};
    use miju_core::{
        backend::memory::MemoryStorage,
        error::BoxDynError,
        task::{builder::TaskBuilder, task_id::TaskId},
        worker::{builder::WorkerBuilder, event::Event, ext::event_listener::EventListenerExt},
    };

    use crate::tick::Tick;

    #[tokio::test]
    async fn eager_worker() {
        let schedule = Schedule::from_str("1/1 * * * * *").unwrap();
        let five_ticks = schedule.upcoming(chrono::Utc).take(5);
        let mut tasks = stream::iter(five_ticks.map(|s| {
            let ts = s.timestamp() as u64;
            let task = TaskBuilder::new(Tick::new(ts)).run_at_timestamp(ts).build();
            Ok(task)
        }));

        let mut memory = MemoryStorage::new();

        memory.send_all(&mut tasks).await.unwrap();

        async fn send_reminder(job: Tick, id: TaskId) -> Result<(), BoxDynError> {
            println!("Running cronjob for timestamp: {:?} with id {}", job, id);
            tokio::time::sleep(Duration::from_secs(1)).await;
            Err("All failing".into())
        }

        let worker = WorkerBuilder::new("rango-tango")
            .backend(memory)
            .on_event(move |ctx, ev| {
                println!("{:?}", ev);
                let ctx = ctx.clone();
                if matches!(ev, Event::Error(_)) {
                    tokio::spawn(async move {
                        tokio::time::sleep(Duration::from_secs(3)).await;
                        ctx.stop().unwrap();
                    });
                }
            })
            .build(send_reminder);
        worker.run().await.unwrap();
    }
}
