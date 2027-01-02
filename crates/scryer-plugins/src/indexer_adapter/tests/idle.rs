//! An instance nobody calls is dropped. The clock is paused: it moves only when
//! a test moves it, or when nothing is left to do but wait for a timer.

use super::*;

fn idle_timer(client: &WasmIndexerClient) -> tokio::task::JoinHandle<()> {
    client
        .component
        .idle
        .task
        .lock()
        .unwrap()
        .take()
        .expect("a call that leaves an instance sets the timer")
}

async fn has_instance(client: &WasmIndexerClient) -> bool {
    client.component.actor.lock().await.is_some()
}

#[tokio::test(start_paused = true)]
async fn an_idle_instance_is_dropped_after_the_period_and_not_before() {
    let client = test_component_client(IndexerMemoryPolicy::default());
    run_probe_action(&client, IndexerErrorOperation::InteractiveSearch).await;
    let left = tokio::time::Instant::now();
    let timer = idle_timer(&client);

    let step = std::time::Duration::from_millis(10);
    tokio::time::advance(ACTOR_IDLE_PERIOD - step).await;
    tokio::task::yield_now().await;
    assert!(!timer.is_finished());
    assert!(has_instance(&client).await);

    timer.await.expect("the timer runs to its end");
    let waited = left.elapsed();
    assert!(
        waited >= ACTOR_IDLE_PERIOD && waited < ACTOR_IDLE_PERIOD + step,
        "{waited:?}"
    );
    assert!(!has_instance(&client).await);

    // The next call has an instance again, and its own timer.
    run_probe_action(&client, IndexerErrorOperation::InteractiveSearch).await;
    assert!(has_instance(&client).await);
    idle_timer(&client)
        .await
        .expect("the timer runs to its end");
    assert!(!has_instance(&client).await);
}

/// The state a plugin keeps, a sign-in among it, is the host's and outlives the
/// instance.
#[tokio::test(start_paused = true)]
async fn plugin_state_survives_an_idle_release() {
    let client = test_component_client(IndexerMemoryPolicy::default());
    let state = BTreeMap::from([("session".to_string(), b"example".to_vec())]);
    client.component.host.seed_state(state.clone());
    run_probe_action(&client, IndexerErrorOperation::InteractiveSearch).await;
    idle_timer(&client)
        .await
        .expect("the timer runs to its end");
    assert!(!has_instance(&client).await);
    assert_eq!(client.component.host.state_snapshot(), state);
}

#[tokio::test(start_paused = true)]
async fn a_call_in_flight_keeps_its_instance_past_the_period() {
    let client = test_component_client(IndexerMemoryPolicy::default());
    run_probe_action(&client, IndexerErrorOperation::InteractiveSearch).await;

    // What a call does: it holds the lock, and sets the timer again when it
    // finishes.
    let timer = idle_timer(&client);
    let in_flight = client.component.actor.lock().await;
    tokio::time::advance(ACTOR_IDLE_PERIOD * 2).await;
    tokio::task::yield_now().await;
    assert!(!timer.is_finished(), "the timer waits for the call");
    assert!(in_flight.is_some());
    client.component.arm_idle_release(client.actor_owner());
    drop(in_flight);

    timer.await.expect("the replaced timer ends");
    assert!(
        has_instance(&client).await,
        "the period starts again when the call finishes"
    );
    idle_timer(&client)
        .await
        .expect("the timer runs to its end");
    assert!(!has_instance(&client).await);
}

/// A caller may give up on a call. The instance goes with the call, not with the
/// timer.
#[tokio::test(start_paused = true)]
async fn the_instance_of_an_abandoned_call_is_dropped_with_it() {
    let client = test_component_client(IndexerMemoryPolicy::default());
    run_probe_action(&client, IndexerErrorOperation::InteractiveSearch).await;
    {
        let mut slot = client.component.actor.lock().await;
        let abandoned = client
            .lease_actor(&mut slot, &CancellationToken::new())
            .await
            .expect("the kept instance");
        drop(abandoned);
    }
    assert!(!has_instance(&client).await);

    // The timer the first call left does nothing to the instance of a later one.
    let stale = idle_timer(&client);
    tokio::time::advance(std::time::Duration::from_millis(10)).await;
    run_probe_action(&client, IndexerErrorOperation::InteractiveSearch).await;
    stale.await.expect("the replaced timer ends");
    assert!(has_instance(&client).await);
}

#[tokio::test(start_paused = true)]
async fn dropping_the_client_cancels_its_timer() {
    let client = test_component_client(IndexerMemoryPolicy::default());
    run_probe_action(&client, IndexerErrorOperation::InteractiveSearch).await;
    let timer = idle_timer(&client);
    let observer = timer.abort_handle();
    client.component.idle.set(Some(timer));
    let dropped = tokio::time::Instant::now();
    drop(client);
    while !observer.is_finished() {
        tokio::task::yield_now().await;
    }
    assert!(dropped.elapsed() < ACTOR_IDLE_PERIOD);
}

#[tokio::test(start_paused = true)]
async fn a_call_that_drops_its_instance_leaves_no_timer() {
    let client = test_component_client(IndexerMemoryPolicy::default());
    run_probe_action(&client, IndexerErrorOperation::InteractiveSearch).await;
    run_probe_action(&client, IndexerErrorOperation::RssSync).await;
    assert!(!has_instance(&client).await);
    assert!(client.component.idle.task.lock().unwrap().is_none());
}
