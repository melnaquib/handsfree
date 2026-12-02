use super::*;

async fn work(n: u32) -> u32 {
    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    n * 2
}

fn sync_fn(n: u32) -> u32 {
    sync_block_on(work(n))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sync_function_gets_the_value_of_the_future() {
    assert_eq!(sync_fn(21), 42);
}

#[tokio::test(flavor = "multi_thread")]
async fn it_works_for_any_output_type() {
    assert_eq!(
        sync_block_on(async { "text".to_string() }),
        "text".to_string()
    );
}
