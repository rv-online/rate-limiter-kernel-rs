
use rate_limiter_kernel_rs::{score_items, unique_groups, WorkItem};

fn main() {
    let items = vec![
        WorkItem { id: "task-a".into(), weight: 25, group: "primary".into() },
        WorkItem { id: "task-b".into(), weight: 85, group: "secondary".into() },
    ];
    println!("scores={:?} groups={:?}", score_items(&items), unique_groups(&items));
}
