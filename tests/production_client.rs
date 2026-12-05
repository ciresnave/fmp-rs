//! `ProductionFmpClient` against a mock server (SYNTHETIC bodies).

use fmp_rs::{ProductionConfig, ProductionFmpClient, Secret};
use serde_json::{json, Value};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn client(server: &MockServer) -> ProductionFmpClient {
    ProductionFmpClient::new(ProductionConfig {
        api_key: Secret::new("SENTINEL_KEY".to_string()),
        base_url: server.uri(),
        enable_tracing: false,
        ..Default::default()
    })
    .await
    .unwrap()
}

/// Answers 200 only when `params` and the API key are in the query string.
async fn serve(route: &str, params: &[(&str, &str)], body: Value) -> MockServer {
    let server = MockServer::start().await;
    let mut mock = Mock::given(method("GET"))
        .and(path(route))
        .and(query_param("apikey", "SENTINEL_KEY"));
    for (k, v) in params {
        mock = mock.and(query_param(*k, *v));
    }
    mock.respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(&server)
        .await;
    server
}

#[tokio::test]
async fn ordinary_json_parses_and_is_served_from_cache() {
    let body = json!([{"a": 1}]);
    let server = serve("/x", &[], body.clone()).await;
    let c = client(&server).await;
    for _ in 0..2 {
        assert_eq!(c.get_cached::<Value>("/x", None).await.unwrap(), body);
    }
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn query_parameters_and_key_go_in_the_url() {
    let server = serve("/x", &[("symbol", "A&B")], json!({"ok": true})).await;
    #[derive(serde::Serialize)]
    struct Q<'a> {
        symbol: &'a str,
    }
    let c = client(&server).await;
    let got: Value = c.get_with_query("/x", &Q { symbol: "A&B" }).await.unwrap();
    assert_eq!(got, json!({"ok": true}));
}

#[tokio::test]
async fn health_check_sends_the_key() {
    let server = serve("/search", &[("query", "AAPL"), ("limit", "1")], json!([])).await;
    assert!(client(&server).await.health_check().await.unwrap());
    // control: a server that rejects the request is reported unhealthy
    let empty = MockServer::start().await;
    assert!(!client(&empty).await.health_check().await.unwrap());
}

#[tokio::test]
async fn quotes_bulk_requests_and_returns_quotes() {
    let quote = json!({"symbol": "AAPL", "name": "Apple", "price": 1.5,
        "changePercentage": 0.1, "change": 0.1, "dayLow": 1.0, "dayHigh": 2.0, "yearHigh": 2.0,
        "yearLow": 1.0, "priceAvg50": 1.0, "priceAvg200": 1.0, "exchange": "NASDAQ",
        "volume": 1, "open": 1.0, "previousClose": 1.0, "timestamp": 1});
    let server = serve("/batch-quote", &[("symbols", "AAPL,MSFT")], json!([quote])).await;
    let got = client(&server)
        .await
        .get_quotes_bulk(&["AAPL", "MSFT"])
        .await
        .unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].symbol, "AAPL");
}

#[tokio::test]
async fn errors_do_not_contain_the_key() {
    let server = MockServer::start().await;
    let c = client(&server).await;
    let status = c.get_cached::<Value>("/missing", None).await.unwrap_err();
    server.reset().await;
    drop(server);
    let transport = ProductionFmpClient::new(ProductionConfig {
        api_key: Secret::new("SENTINEL_KEY".to_string()),
        base_url: "http://127.0.0.1:1".to_string(),
        enable_tracing: false,
        retry: fmp_rs::RetryConfig {
            max_retries: 1,
            ..Default::default()
        },
        ..Default::default()
    })
    .await
    .unwrap()
    .get_cached::<Value>("/x", None)
    .await
    .unwrap_err();
    for e in [status, transport] {
        let shown = format!("{e} {e:?}");
        assert!(!shown.contains("SENTINEL_KEY"), "{shown}");
    }
}

#[tokio::test]
async fn get_quote_and_wrapper_use_the_symbol_query_route() {
    let quote = json!({"symbol": "A&B", "name": "n", "price": 1.5,
        "changePercentage": 0.1, "change": 0.1, "dayLow": 1.0, "dayHigh": 2.0, "yearHigh": 2.0,
        "yearLow": 1.0, "priceAvg50": 1.0, "priceAvg200": 1.0, "exchange": "NASDAQ",
        "volume": 1, "open": 1.0, "previousClose": 1.0, "timestamp": 1});
    let server = serve("/quote", &[("symbol", "A&B")], json!([quote])).await;
    let c = client(&server).await;
    let direct = c.get_quote("A&B").await;
    c.cleanup_cache().await;
    let wrapped = c.quote().get_quote("A&B").await;

    // control: the old `quote/{symbol}` shape is no longer requested
    let sent = server.received_requests().await.unwrap();
    assert!(!sent.is_empty());
    for r in &sent {
        assert_eq!(r.url.path(), "/quote", "{}", r.url.path());
    }
    assert_eq!(direct.unwrap()[0].symbol, "A&B");
    assert_eq!(wrapped.unwrap()[0]["symbol"], "A&B");
}

#[tokio::test]
async fn a_query_in_the_endpoint_is_sent_once() {
    let server = serve("/x", &[("a", "1"), ("b", "2")], json!({})).await;
    let c = client(&server).await;
    let _: Value = c.get_with_query("/x?a=1", &[("b", "2")]).await.unwrap();
    let sent = server.received_requests().await.unwrap();
    let keys: Vec<_> = sent[0].url.query_pairs().map(|(k, _)| k).collect();
    assert_eq!(keys, ["a", "b", "apikey"]);
}

#[tokio::test]
async fn health_check_is_not_answered_from_the_cache() {
    let server = serve("/search", &[], json!([])).await;
    let c = client(&server).await;
    assert!(c.health_check().await.unwrap());
    server.reset().await;
    assert!(!c.health_check().await.unwrap());
}

#[tokio::test]
async fn a_body_that_does_not_fit_the_type_is_not_cached() {
    let server = serve("/x", &[], json!({"a": 1})).await;
    let c = client(&server).await;
    assert!(c.get_cached::<Vec<u8>>("/x", None).await.is_err());
    assert!(c.get_cached::<Value>("/x", None).await.is_ok());
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

#[tokio::test]
async fn zero_chunk_size_is_an_error() {
    let server = MockServer::start().await;
    let c = ProductionFmpClient::new(ProductionConfig {
        api_key: Secret::new("SENTINEL_KEY".to_string()),
        base_url: server.uri(),
        enable_tracing: false,
        bulk_processing: fmp_rs::BulkProcessingConfig {
            chunk_size: 0,
            ..Default::default()
        },
        ..Default::default()
    })
    .await
    .unwrap();
    let done = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        c.get_quotes_bulk(&["AAPL"]),
    )
    .await
    .expect("must not loop");
    assert!(done.is_err());
}
