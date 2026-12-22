#[tokio::test]
async fn malformed_outcomes_do_not_retire_waiter_and_duplicates_are_false() {
    let (writer, task, _) =
        super::super::writer::start_rpc_writer(std::io::sink(), Default::default());
    let backend = ExternalTools::detached(writer);
    let request = backend.broker.register().unwrap();
    let id = request.id.clone();
    for mut malformed in [
        json!({}),
        json!({"cancelled":false}),
        json!({"cancelled":null}),
        json!({"result":null}),
        json!({"error":null}),
        json!({"error":{}}),
        json!({"result":{"content":[]},"error":"bad"}),
        json!({"result":{"content":[]},"cancelled":true}),
        json!({"error":"bad","cancelled":true}),
        json!({"result":{"content":[],"isError":"true"}}),
        json!({"result":{"content":[{"type":"image","data":"!","mimeType":"image/png"}]}}),
        json!({"result":{"content":[{"type":"text","text":42}]}}),
    ] {
        malformed["requestId"] = json!(id);
        assert!(backend.respond(&malformed).is_err(), "{malformed}");
    }
    assert!(backend
        .respond(&json!({"requestId":id,"result":{"content":[]}}))
        .unwrap());
    assert!(!backend
        .respond(&json!({"requestId":id,"cancelled":true}))
        .unwrap());
    assert_eq!(
        request
            .wait(Duration::from_secs(1), &CancellationToken::new())
            .await
            .unwrap(),
        json!({"content":[]})
    );
    assert!(!backend
        .respond(&json!({"requestId":id,"error":"late"}))
        .unwrap());
    backend.shutdown();
    task.await.unwrap().unwrap();
}

#[test]
fn text_signatures_and_annotations_are_metadata_only() {
    let raw = json!({"content":[{"type":"text","text":"answer","textSignature":"untrusted","annotations":{"secret":true}}]});
    let result = decode_result(raw.clone()).unwrap();
    assert_eq!(result.content, vec![TextContentOrImage::text("answer")]);
    assert_eq!(result.details["externalToolResult"], raw);
}

#[tokio::test]
async fn definition_timeout_replaces_the_default() {
    let (writer, task, _) =
        super::super::writer::start_rpc_writer(std::io::sink(), Default::default());
    let backend = ExternalTools::detached(writer);
    let call = |timeout_ms: Option<u64>| {
        let mut definition =
            json!({"name":"wait","description":"","inputSchema":{"type":"object"}});
        if let Some(ms) = timeout_ms {
            definition["timeoutMs"] = json!(ms);
        }
        let tool = rpi_tools::tools::external::create_external_tool(
            serde_json::from_value(definition).unwrap(),
            backend.clone(),
        );
        async move {
            tool.execute(
                "call",
                json!({}),
                CancellationToken::new(),
                Arc::new(|_| {}),
            )
            .await
        }
    };
    let short = tokio::time::timeout(Duration::from_secs(5), call(Some(20)))
        .await
        .expect("the definition's timeout ends the call");
    assert!(matches!(short, Err(AgentError::Tool(ref message)) if message.contains("timed out")));
    assert!(
        tokio::time::timeout(Duration::from_millis(200), call(None))
            .await
            .is_err(),
        "a call without timeoutMs keeps waiting"
    );
    backend.shutdown();
    task.await.unwrap().unwrap();
}
