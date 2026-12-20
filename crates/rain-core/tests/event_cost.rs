use std::hint::black_box;
use std::time::{Duration, Instant};

use rain_core::session::EVENT_RING_CAP;
use rain_core::{Event, EventKind, Shared};

#[test]
#[ignore = "release clock measurement"]
fn reading_a_full_event_ring() {
    let shared = Shared::default();
    for _ in 0..2 * EVENT_RING_CAP {
        shared.push_event(Event {
            kind: EventKind::Reply,
            data: serde_json::json!({"body": "x".repeat(1024)}),
            ..Event::default()
        });
    }
    let head = shared.event_seq();
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..200_000 {
            black_box(shared.events_since(black_box(head), &[EventKind::Ask]));
        }
        let idle = start.elapsed() / 200_000;
        let start = Instant::now();
        for _ in 0..500 {
            black_box(shared.wait_events(0, Duration::ZERO, |_| true));
        }
        eprintln!("caught up {idle:?}, full replay {:?}", start.elapsed() / 500);
    }
}
