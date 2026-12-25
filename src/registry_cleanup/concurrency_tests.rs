use std::{sync::atomic::Ordering, time::Duration};

use super::{
    delete_with_settings,
    mock_registry::{hosted, settings, start_gated_registry},
    MAX_CONCURRENT_DELETES,
};
use crate::workspaces::SoleOwnedWorkspace;

const USER: &str = "auth0|owner";

#[tokio::test]
async fn workspace_deletes_overlap_but_never_exceed_the_limit() {
    let workspaces: Vec<SoleOwnedWorkspace> =
        (1..=6).map(|n| hosted(&format!("workspace_{n}"))).collect();
    let refs: Vec<&SoleOwnedWorkspace> = workspaces.iter().collect();
    // Requests are released in pairs. Serial deletes never pair up, so the timeout ends the
    // test as a failure instead of hanging. It is an upper bound, not a sleep.
    let (base_url, registry) = start_gated_registry(2).await;
    let (settings, _) = settings(&base_url);

    tokio::time::timeout(
        Duration::from_secs(10),
        delete_with_settings(
            &reqwest::Client::new(),
            &settings,
            USER,
            &refs,
            Duration::ZERO,
        ),
    )
    .await
    .expect("deletes overlap: a serial loop would never pair two requests");

    assert_eq!(
        registry.requests.lock().unwrap().len(),
        6,
        "every workspace"
    );
    let peak = registry.peak.load(Ordering::SeqCst);
    assert!(peak > 1, "the deletes overlap, peak {peak}");
    assert!(
        peak <= MAX_CONCURRENT_DELETES,
        "the limit holds, peak {peak}"
    );
}
