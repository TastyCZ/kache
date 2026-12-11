use super::*;

fn job(n: usize) -> UploadJob {
    UploadJob {
        key: format!("{n:064x}"),
        entry_dir: String::new(),
        crate_name: format!("crate{n}"),
        client_epoch: 0,
        client_version: None,
    }
}

#[test]
fn a_full_queue_drops_its_oldest_upload() {
    let intake = UploadIntake::new(2);
    assert!(intake.push(job(1)), "the first offer starts the task");
    assert!(!intake.push(job(2)), "which the next ones find running");
    assert!(!intake.push(job(3)));
    assert_eq!(intake.next(), Some(job(2)));
    assert_eq!(intake.next(), Some(job(3)));
    assert_eq!(intake.next(), None);
    assert!(intake.push(job(4)), "a task that ended is started again");
}

#[tokio::test(start_paused = true)]
async fn a_drain_gives_up_on_an_intent_that_never_gets_written() {
    let intake = UploadIntake::new(2);
    assert_eq!(intake.drain(Duration::from_secs(5)).await, 0, "idle");
    intake.push(job(1));
    intake.push(job(2));
    let _written_forever = intake.next();
    assert_eq!(intake.drain(Duration::from_secs(5)).await, 2);
}
