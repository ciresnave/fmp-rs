//! FMP answered 404 with body `[]` for the legacy-shaped `/stable` paths (probed 2026-12-04).
//! That must reach the caller as an error, never as an empty list.

use fmp_rs::{Error, FmpClient, ScreenerCriteria};
use wiremock::{matchers::any, Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn http_404_with_empty_array_is_an_error() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(404).set_body_raw("[]", "application/json"))
        .mount(&server)
        .await;
    let c = FmpClient::builder()
        .api_key("k")
        .base_url(server.uri())
        .build()
        .unwrap();
    let criteria = ScreenerCriteria::default();
    let mut wrong = Vec::new();
    let mut calls = 0;

    macro_rules! check {
        ($($call:expr),+ $(,)?) => {$(
            calls += 1;
            match $call.await {
                Err(Error::NotFound(body)) if body == "[]" => {}
                other => wrong.push(format!("{}: {:?}", stringify!($call), other.map(|v| v.len()))),
            }
        )+};
    }

    check!(
        c.analyst().get_price_targets("AAPL"),
        c.analyst().get_grades("AAPL"),
        c.analyst().get_recommendation_consensus("AAPL"),
        c.bulk().get_bulk_stock_prices(),
        c.bulk().get_bulk_financial_statements("annual", None),
        c.bulk().get_bulk_etf_holdings(),
        c.bulk().get_bulk_insider_trades(),
        c.bulk().get_bulk_institutional_holdings(None),
        c.bulk().get_bulk_earnings_estimates("annual"),
        c.bulk().get_bulk_data_info(),
        c.bulk().get_historical_prices_metadata(None),
        c.charts().get_historical_dividends("AAPL"),
        c.charts().get_stock_splits("AAPL"),
        c.commodities().get_commodity_list(),
        c.commodities().get_commodity_quote("GCUSD"),
        c.commodities()
            .get_commodity_historical("GCUSD", None, None),
        c.company_info().get_rating("AAPL"),
        c.company_info().get_historical_rating("AAPL", None),
        c.congress().get_congressional_trades(None),
        c.congress().get_house_trades(None),
        c.congress().get_insider_trades("AAPL", None),
        c.congress().get_insider_stats("AAPL"),
        c.congress().get_insider_roster("AAPL"),
        c.congress().get_congressional_summary(None),
        c.congress().get_insider_ownership("AAPL"),
        c.crypto().get_crypto_list(),
        c.crypto().get_crypto_quote("BTCUSD"),
        c.crypto().get_crypto_historical("BTCUSD", None, None),
        c.forex().get_forex_list(),
        c.forex().get_forex_quote("EURUSD"),
        c.forex().get_forex_historical("EURUSD", None, None),
        c.indexes().get_index_list(),
        c.indexes().get_index_quote("^GSPC"),
        c.indexes().get_index_historical("^GSPC", None, None),
        c.indexes().get_index_constituents("sp500"),
        c.news().get_symbol_news("AAPL", None, None),
        c.news().get_symbols_news(&["AAPL"], None, None),
        c.stock_directory().screen_stocks(&criteria),
        c.stock_directory().get_tradable_symbols(),
        c.stock_directory().is_symbol_available("AAPL"),
    );

    assert!(wrong.is_empty(), "{wrong:#?}");
    // every call reached the server, so no error came from before the request
    assert_eq!(server.received_requests().await.unwrap().len(), calls);
}
