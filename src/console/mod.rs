mod default;
mod inspire;
mod rename;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // Each `schedule:run` is its own process, so overlap locks need a store they all share...
    schedule.use_cache("file");

    schedule.command("inspire").hourly().without_overlapping();
}
