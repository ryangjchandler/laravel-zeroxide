# Scheduling

Your schedule lives in `src/console/mod.rs`:

```rust
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
```

List the scheduled tasks and their next run times with:

```shell
cargo run -- schedule:list
```

## Running the scheduler

On a server, add one cron entry that runs your binary's `schedule:run` command every minute. It runs every task due in that minute:

```cron
* * * * * cd /path/to/acme && ./acme schedule:run >> /dev/null 2>&1
```

To run the scheduler without cron, such as in a container or on your own machine, keep `schedule:work` running instead. It runs `schedule:run` at the start of every minute until you stop it.

## Overlap and shared state

Each `schedule:run` is a separate process. Options that coordinate between runs, such as `without_overlapping` and `on_one_runner`, keep their locks in the cache, so they need a shared cache store such as `database` or `redis` rather than the `memory` store in `.env.example`. Enable the matching [framework feature](configuration.md#optional-framework-features) and set `CACHE_STORE`, or call `schedule.use_cache(..)`.

The [scheduling guide](https://laravel.com/rust/docs/scheduling) covers frequencies, timezones, overlap, sub-minute tasks, hooks, and testing.
