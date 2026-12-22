use clap::Parser as _;
use time::{OffsetDateTime, Time};

use crate::display::{Display, Pixelmatrix};

mod cli;
mod display;
mod math;
mod remaining;
mod timeloop;

fn main() {
    let matches = cli::Cli::parse();

    let now = OffsetDateTime::now_local().expect("Should get current local time");

    let start = matches.starttime.as_ref().map_or(now, |starttime| {
        now.replace_time(
            parse_time_string(starttime)
                .expect("starttime could not be read from the command line"),
        )
    });

    let mut end = now.replace_time(
        parse_time_string(&matches.endtime)
            .expect("endtime could not be read from the command line"),
    );

    if end.unix_timestamp() - start.unix_timestamp() <= 0
        || end.unix_timestamp() - now.unix_timestamp() <= 0
    {
        end += time::Duration::days(1);
    }

    let displays = {
        let mut displays: Vec<Box<dyn Display>> = Vec::new();

        if let Some(addr) = &matches.pixelmatrix {
            let target = Pixelmatrix::new(addr).expect("failed to connect to pixelmatrix");
            displays.push(Box::new(target));
        }

        if let Some(url) = &matches.http_textmatrix {
            let target = display::Retry::new(
                display::HttpMatrix::new(url).expect("failed to connect to http textmatrix"),
            );
            displays.push(Box::new(target));
        }

        displays
    };

    println!("Now:   {now}");
    println!("Start: {start}");
    println!("End:   {end}");

    timeloop::timeloop(&start, &end, displays);
}

fn parse_time_string(timestring: &str) -> Option<Time> {
    let segments = timestring
        .split(':')
        .map(str::parse::<u8>)
        .map(Result::ok)
        .collect::<Option<Vec<_>>>()?;
    match segments.as_slice() {
        [hour, minute, second] => Time::from_hms(*hour, *minute, *second).ok(),
        [hour, minute] => Time::from_hms(*hour, *minute, 0).ok(),
        _ => None,
    }
}
