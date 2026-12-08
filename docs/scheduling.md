# Scheduling

Your schedule lives in `src/console/mod.rs`:

```rust
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.use_cache("file");

    schedule.command("inspire").hourly().without_overlapping();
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

Each `schedule:run` is a separate process. Options that coordinate between runs, such as `without_overlapping`, keep their locks in the cache, so every run must use the same store. The `memory` store lives inside one process, so it can't do that.

The template's schedule calls `schedule.use_cache("file")`, which keeps the scheduler's locks in the [file store](configuration.md#the-file-cache-store). If one run of a `without_overlapping` task is still going when the next minute's `schedule:run` starts, the new run skips it. This needs no database or Redis, and it works whatever `CACHE_STORE` the rest of your application uses.

The file store only coordinates processes on one machine. If several servers run your scheduler, and especially if you use `on_one_runner`, switch to a store they all share: enable the `redis` or a database [framework feature](configuration.md#optional-framework-features), then pass that store to `use_cache`.

If a crash leaves a lock behind, `schedule:clear-cache` removes it.

The [scheduling guide](https://laravel.com/rust/docs/scheduling) covers frequencies, timezones, overlap, sub-minute tasks, hooks, and testing.
