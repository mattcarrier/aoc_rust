use std::time::SystemTime;

pub fn timed_execution<F, T>(f: F) -> (T, u128)
where
    F: FnOnce() -> T,
{
    let start_time = SystemTime::now();
    let result = f();
    (
        result,
        SystemTime::now()
            .duration_since(start_time)
            .unwrap()
            .as_millis(),
    )
}
