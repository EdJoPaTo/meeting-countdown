use std::thread::sleep;
use std::time::Duration;

use time::OffsetDateTime;

use crate::display::Display;
use crate::math::calc_relative_position;
use crate::remaining::Remaining;

pub fn timeloop(start: &OffsetDateTime, end: &OffsetDateTime, mut displays: Vec<Box<dyn Display>>) {
    let now = OffsetDateTime::now_local().unwrap();
    if let Ok(duration) = (now - *start).try_into() {
        println!("wait till start");
        for display in &mut displays {
            if let Err(err) = display.clear() {
                println!("Display Error {err:#}");
            }
        }
        sleep(duration);
    }

    loop {
        let now = OffsetDateTime::now_local().unwrap();
        let Ok(duration): Result<Duration, _> = (*end - now).try_into() else {
            break;
        };

        let remaining: Remaining = duration.into();
        let position = calc_relative_position(
            start.unix_timestamp(),
            end.unix_timestamp(),
            now.unix_timestamp(),
        );

        let remaining_seconds = duration.as_secs_f32();
        println!(
            "{:>2}:{:02}:{:02} {:8.1} sec {:6.1} min {:2.2}% {:?}",
            now.hour(),
            now.minute(),
            now.second(),
            remaining_seconds,
            remaining_seconds / 60.0,
            position * 100.0,
            remaining,
        );

        let update_interval = remaining.update_interval();

        for display in &mut displays {
            if let Err(err) = display.show_remaining(position, remaining) {
                println!("Display Error {err:#}");
            }
        }

        sleep_until_second(update_interval);
    }

    let now = OffsetDateTime::now_local().unwrap().time();
    println!(
        "{:>2}:{:02}:{:02} end!",
        now.hour(),
        now.minute(),
        now.second()
    );
}

fn sleep_until_second(modulo: u8) {
    let now = OffsetDateTime::now_local().unwrap();
    let remaining_nanoseconds = 1_000_000_000 - now.nanosecond();

    let current_second = now.second();
    let remaining_seconds = modulo - (current_second % modulo) - 1;

    sleep(Duration::new(
        u64::from(remaining_seconds),
        remaining_nanoseconds,
    ));
}
