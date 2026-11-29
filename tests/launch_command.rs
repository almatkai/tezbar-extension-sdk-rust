use serde_json::json;
use tezbar_extension_sdk::*;

/// `host.window.launchCommand` (Tezbar 0.3.0-beta.18+) opens one of the package's own
/// view commands. It is a `window` service: without that grant nothing is sent.
#[tokio::test]
async fn launch_command_rpc_requires_window_grant_and_reaches_the_host() {
    let params = json!({"commandName":"color-wheel","launchContext":{"color":"#3849FF"}});
    let denied = TestContext::new(ExtensionPaths::default(), &[]);
    assert!(denied
        .context
        .host("host.window.launchCommand", params.clone())
        .await
        .unwrap_err()
        .contains("not granted"));
    assert!(denied.calls().is_empty());

    let test = TestContext::new(ExtensionPaths::default(), &["window"]);
    let reply = json!({"status":"accepted"});
    test.reply(Ok(reply.clone()));
    assert_eq!(
        test.run(
            test.context
                .host("host.window.launchCommand", params.clone())
        )
        .await
        .unwrap(),
        reply
    );
    let call = test.calls().last().unwrap().clone();
    assert_eq!(call["method"], "host.window.launchCommand");
    assert_eq!(call["params"], params);

    // An older host that does not know the method answers with an error the
    // extension can fall back on.
    test.reply(Err(
        "Unknown typed host capability: host.window.launchCommand".into(),
    ));
    assert!(test
        .run(test.context.host("host.window.launchCommand", params))
        .await
        .is_err());
    assert_eq!(test.calls().len(), 2);
}
