mod common;

use common::{parse, Env};
use serde_json::json;

const CHAT: &str = "/api/documents/chat/";

#[tokio::test]
async fn ask_documents_returns_the_answer_and_its_references() {
    let env = Env::new().await;
    env.mock_text(
        "POST",
        CHAT,
        200,
        "Three months.\n\nSee § 4.\n\n__PAPERLESS_CHAT_METADATA__{\"references\":[{\"id\":7,\"title\":\"Lease\"}]}",
    )
    .await;
    let out = env
        .call(
            "ask_documents",
            json!({"question": "What is the notice period?"}),
        )
        .await;
    assert!(!out.is_error, "{}", out.text);
    assert_eq!(
        parse(&out.text),
        json!({"answer": "Three months.\n\nSee § 4.", "references": [{"id": 7, "title": "Lease"}]})
    );
    let requests = env.requests().await;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].path, CHAT);
    assert_eq!(
        requests[0].json(),
        json!({"q": "What is the notice period?"})
    );
}

#[tokio::test]
async fn ask_documents_can_be_limited_to_one_document() {
    let env = Env::new().await;
    env.mock_text("POST", CHAT, 200, "Yes.").await;
    let out = env
        .call(
            "ask_documents",
            json!({"question": "Signed?", "document_id": 7}),
        )
        .await;
    assert_eq!(
        parse(&out.text),
        json!({"answer": "Yes.", "references": []})
    );
    assert_eq!(
        env.requests().await[0].json(),
        json!({"q": "Signed?", "document_id": 7})
    );
}

#[tokio::test]
async fn ask_documents_reports_a_failed_generation_as_an_error() {
    let env = Env::new().await;
    env.mock_text(
        "POST",
        CHAT,
        200,
        "The notice period isSorry, something went wrong while generating a response.",
    )
    .await;
    let out = env.call("ask_documents", json!({"question": "?"})).await;
    assert!(out.is_error);
    assert!(out.text.contains("could not generate"), "{}", out.text);
}

#[tokio::test]
async fn ask_documents_passes_on_http_errors() {
    let env = Env::new().await;
    env.mock_text("POST", CHAT, 400, "AI is required for this feature")
        .await;
    let out = env.call("ask_documents", json!({"question": "?"})).await;
    assert!(out.is_error);
    assert!(
        out.text
            .contains("400 Bad Request: AI is required for this feature"),
        "{}",
        out.text
    );
}

#[tokio::test]
async fn ask_documents_rejects_an_empty_question() {
    let env = Env::new().await;
    let out = env.call("ask_documents", json!({"question": ""})).await;
    assert!(out.is_error);
    assert!(env.requests().await.is_empty());
}
