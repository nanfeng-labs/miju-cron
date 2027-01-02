//! Regression tests for v0.4.2 cron fixes.

#[cfg(feature = "builder")]
#[test]
fn schedule_builder_minute_clears_previous_interval() {
    use chrono::TimeZone;
    use miju_cron::{Schedule, Tick, builder::schedule};

    let every_min = schedule()
        .every(5)
        .minutes()
        .minute()
        .build::<chrono::Utc>();
    let start = Tick::new(
        chrono::Utc
            .with_ymd_and_hms(2026, 1, 1, 0, 0, 0)
            .unwrap()
            .timestamp() as u64,
    );
    let next = every_min.next_after(&start, &chrono::Utc).unwrap();
    assert_eq!(next.get_timestamp() - start.get_timestamp(), 60);
}

#[cfg(feature = "cron")]
#[test]
fn cron_dst_fallback_is_strictly_monotonic_and_covers_second_fold_hour() {
    use std::str::FromStr;

    use chrono::TimeZone;
    use chrono_tz::America::New_York;
    use miju_cron::{Schedule, Tick};

    // Fires at :00 and :30 past every hour.
    let schedule = cron::Schedule::from_str("0 0,30 * * * *").unwrap();
    // Start at 2026-11-01T00:45:00-04:00 (EDT) before the 02:00->01:00 fall-back.
    let mut cursor = Tick::new(
        New_York
            .with_ymd_and_hms(2026, 11, 1, 0, 45, 0)
            .unwrap()
            .timestamp() as u64,
    );
    let mut seen = Vec::new();
    for _ in 0..6 {
        let next = schedule.next_after(&cursor, &New_York).unwrap();
        assert!(
            next.get_timestamp() > cursor.get_timestamp(),
            "non-monotonic tick: prev={} next={}",
            cursor.get_timestamp(),
            next.get_timestamp()
        );
        let dt = New_York
            .timestamp_opt(next.get_timestamp() as i64, 0)
            .single()
            .unwrap();
        seen.push(dt.to_rfc3339());
        cursor = next;
    }
    assert_eq!(
        seen,
        vec![
            "2026-11-01T01:00:00-04:00",
            "2026-11-01T01:30:00-04:00",
            "2026-11-01T01:00:00-05:00",
            "2026-11-01T01:30:00-05:00",
            "2026-11-01T02:00:00-05:00",
            "2026-11-01T02:30:00-05:00",
        ]
    );

    // Annual schedule landing on the fall-back date must still fire the second occurrence
    // even when the next year's date has the same offset or crosses a spring-forward cycle.
    for (zone, expr, from_rfc3339, expected_rfc3339) in [
        (
            New_York,
            "0 30 1 1 11 *",
            "2026-11-01T01:30:00-04:00",
            "2026-11-01T01:30:00-05:00",
        ),
        (
            New_York,
            "0 30 1 7 11 *",
            "2021-11-07T01:30:00-04:00",
            "2021-11-07T01:30:00-05:00",
        ),
        (
            chrono_tz::Australia::Lord_Howe,
            "0 30 1 5 4 *",
            "2026-04-05T01:30:00+11:00",
            "2026-04-05T01:30:00+10:30",
        ),
    ] {
        let sched = cron::Schedule::from_str(expr).unwrap();
        let from: chrono::DateTime<chrono::Utc> = from_rfc3339.parse().unwrap();
        let next = sched
            .next_after(&Tick::new(from.timestamp() as u64), &zone)
            .unwrap();
        let dt = zone
            .timestamp_opt(next.get_timestamp() as i64, 0)
            .single()
            .unwrap();
        assert_eq!(
            dt.to_rfc3339(),
            expected_rfc3339,
            "{expr} from {from_rfc3339}"
        );
    }
}

#[cfg(feature = "english")]
#[test]
fn english_routine_dst_fallback_is_strictly_monotonic() {
    use chrono::TimeZone;
    use chrono_tz::America::New_York;
    use miju_cron::{Schedule, Tick, english::EnglishRoutine};

    let routine = EnglishRoutine::new("every 30 minutes").unwrap();
    let mut cursor = Tick::new(
        New_York
            .with_ymd_and_hms(2026, 11, 1, 0, 45, 0)
            .unwrap()
            .timestamp() as u64,
    );
    for _ in 0..6 {
        let next = routine.next_after(&cursor, &New_York).unwrap();
        assert!(next.get_timestamp() > cursor.get_timestamp());
        cursor = next;
    }
}

#[cfg(feature = "cron")]
#[tokio::test]
async fn scheduler_guards_against_non_monotonic_custom_schedule() {
    use std::task::{Context, Poll};

    use futures_util::task::noop_waker_ref;
    use miju_core::{backend::Backend, worker::context::WorkerContext};
    use miju_cron::{CronScheduler, MissedTickPolicy, Schedule, Tick, timezone::Utc};

    #[derive(Clone)]
    struct RepeatingSchedule(u64);

    impl Schedule<Utc> for RepeatingSchedule {
        fn next_after(&self, _: &Tick<Utc>, _: &Utc) -> Option<Tick<Utc>> {
            Some(Tick::new(self.0))
        }
    }

    for policy in [MissedTickPolicy::Once, MissedTickPolicy::CatchUp] {
        let mut scheduler = CronScheduler::new(RepeatingSchedule(1))
            .missed_ticks(policy)
            .resume_after(&Tick::<Utc>::new(10));
        let worker = WorkerContext::new("monotonic-guard");
        let mut cx = Context::from_waker(noop_waker_ref());
        // Schedule returns 1 <= cursor 10, so backend treats it as exhausted rather than looping.
        assert!(matches!(
            Backend::poll_next(&mut scheduler, &mut cx, &worker),
            Poll::Ready(None)
        ));
    }
}
