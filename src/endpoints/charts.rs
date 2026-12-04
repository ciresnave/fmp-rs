//! Historical price chart endpoints

use crate::client::FmpClient;
use crate::error::Result;
use crate::models::charts::{HistoricalDividend, HistoricalPrice, IntradayPrice, StockSplit};
use crate::models::common::Timeframe;
use serde::Serialize;

/// Historical price chart API endpoints
pub struct Charts {
    client: FmpClient,
}

impl Charts {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get historical daily prices (EOD - End of Day)
    pub async fn get_historical_prices(
        &self,
        symbol: &str,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<HistoricalPrice>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/historical-price-eod/full");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get intraday prices
    pub async fn get_intraday_prices(
        &self,
        symbol: &str,
        timeframe: Timeframe,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<IntradayPrice>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/historical-chart/{}", timeframe));
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get 1-minute intraday prices
    pub async fn get_1min_prices(
        &self,
        symbol: &str,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<IntradayPrice>> {
        self.get_intraday_prices(symbol, Timeframe::OneMinute, from, to)
            .await
    }

    /// Get 5-minute intraday prices
    pub async fn get_5min_prices(
        &self,
        symbol: &str,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<IntradayPrice>> {
        self.get_intraday_prices(symbol, Timeframe::FiveMinutes, from, to)
            .await
    }

    /// Get 15-minute intraday prices
    pub async fn get_15min_prices(
        &self,
        symbol: &str,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<IntradayPrice>> {
        self.get_intraday_prices(symbol, Timeframe::FifteenMinutes, from, to)
            .await
    }

    /// Get 30-minute intraday prices
    pub async fn get_30min_prices(
        &self,
        symbol: &str,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<IntradayPrice>> {
        self.get_intraday_prices(symbol, Timeframe::ThirtyMinutes, from, to)
            .await
    }

    /// Get 1-hour intraday prices
    pub async fn get_1hour_prices(
        &self,
        symbol: &str,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<IntradayPrice>> {
        self.get_intraday_prices(symbol, Timeframe::OneHour, from, to)
            .await
    }

    /// Get 4-hour intraday prices
    pub async fn get_4hour_prices(
        &self,
        symbol: &str,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<IntradayPrice>> {
        self.get_intraday_prices(symbol, Timeframe::FourHours, from, to)
            .await
    }

    /// Get historical dividend data
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let dividends = client.charts().get_historical_dividends("AAPL").await?;
    /// for div in dividends.iter().take(5) {
    ///     println!("{}: ${:.2} (Adjusted: ${:.2})",
    ///         div.date, div.dividend, div.adj_dividend);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_historical_dividends(&self, symbol: &str) -> Result<Vec<HistoricalDividend>> {
        self.client
            .get_keyed(
                &format!("historical-price-full/stock_dividend/{}", symbol),
                &(),
            )
            .await
    }

    /// Get stock split history
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let splits = client.charts().get_stock_splits("AAPL").await?;
    /// for split in splits {
    ///     println!("{}: {}:{} split", split.date, split.numerator, split.denominator);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_stock_splits(&self, symbol: &str) -> Result<Vec<StockSplit>> {
        self.client
            .get_keyed(
                &format!("historical-price-full/stock_split/{}", symbol),
                &(),
            )
            .await
    }

    /// Get survivor bias free EOD prices
    ///
    /// This includes data for delisted companies, providing a more complete
    /// picture of historical market data without survivor bias.
    ///
    /// # Arguments
    /// * `date` - Date in YYYY-MM-DD format
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let prices = client.charts().get_survivor_bias_free_eod("2024-01-01").await?;
    /// println!("Total symbols on 2024-01-01: {}", prices.len());
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_survivor_bias_free_eod(&self, date: &str) -> Result<Vec<HistoricalPrice>> {
        self.client
            .get_keyed("batch-request-end-of-day-prices", &[("date", date)])
            .await
    }
}

#[cfg(test)]
mod tests {
    //! Every body here is SYNTHETIC (built from the model fields, not recorded):
    //! these tests check request paths, parameters and decoding, not FMP's real shapes.
    use super::*;
    use serde_json::{json, Value};
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    /// Serve `body` once at `route`, requiring `params` and the API key.
    async fn serve(route: &str, params: &[(&str, &str)], status: u16, body: Value) -> MockServer {
        let server = MockServer::start().await;
        let mut mock = Mock::given(method("GET"))
            .and(path(route))
            .and(query_param("apikey", "test_key"));
        for (name, value) in params {
            mock = mock.and(query_param(*name, *value));
        }
        mock.respond_with(ResponseTemplate::new(status).set_body_json(body))
            .expect(1)
            .mount(&server)
            .await;
        server
    }

    fn client(server: &MockServer) -> FmpClient {
        FmpClient::builder()
            .api_key("test_key")
            .base_url(server.uri())
            .build()
            .unwrap()
    }

    fn eod() -> Value {
        let mut row = json!({"date": "2024-01-02", "label": "x", "volume": 7,
            "unadjustedVolume": 7});
        for key in [
            "open",
            "high",
            "low",
            "close",
            "adjClose",
            "change",
            "changePercent",
            "vwap",
            "changeOverTime",
        ] {
            row[key] = json!(1.5);
        }
        json!([row])
    }

    fn bar() -> Value {
        json!([{"date": "2024-01-02", "open": 1.5, "high": 1.5, "low": 1.5, "close": 1.5,
            "volume": 7}])
    }

    #[tokio::test]
    async fn test_get_historical_prices() {
        let server = serve(
            "/historical-price-eod/full",
            &[("symbol", "AAPL")],
            200,
            eod(),
        )
        .await;
        let got = client(&server)
            .charts()
            .get_historical_prices("AAPL", None, None)
            .await
            .unwrap();
        assert_eq!(got[0].volume, 7);
    }

    #[tokio::test]
    async fn test_get_historical_prices_with_date_range() {
        let server = serve(
            "/historical-price-eod/full",
            &[
                ("symbol", "AAPL"),
                ("from", "2024-01-01"),
                ("to", "2024-12-31"),
            ],
            200,
            eod(),
        )
        .await;
        let got = client(&server)
            .charts()
            .get_historical_prices("AAPL", Some("2024-01-01"), Some("2024-12-31"))
            .await
            .unwrap();
        assert_eq!(got[0].volume, 7);
    }

    #[tokio::test]
    async fn test_get_1min_prices() {
        let server = serve("/historical-chart/1min", &[("symbol", "AAPL")], 200, bar()).await;
        let got = client(&server)
            .charts()
            .get_1min_prices("AAPL", None, None)
            .await
            .unwrap();
        assert_eq!(got[0].volume, 7);
    }

    #[tokio::test]
    async fn test_get_5min_prices() {
        let server = serve("/historical-chart/5min", &[("symbol", "AAPL")], 200, bar()).await;
        let got = client(&server)
            .charts()
            .get_5min_prices("AAPL", None, None)
            .await
            .unwrap();
        assert_eq!(got[0].volume, 7);
    }

    #[tokio::test]
    async fn test_get_15min_prices() {
        let server = serve("/historical-chart/15min", &[("symbol", "AAPL")], 200, bar()).await;
        let got = client(&server)
            .charts()
            .get_15min_prices("AAPL", None, None)
            .await
            .unwrap();
        assert_eq!(got[0].volume, 7);
    }

    #[tokio::test]
    async fn test_get_30min_prices() {
        let server = serve("/historical-chart/30min", &[("symbol", "AAPL")], 200, bar()).await;
        let got = client(&server)
            .charts()
            .get_30min_prices("AAPL", None, None)
            .await
            .unwrap();
        assert_eq!(got[0].volume, 7);
    }

    #[tokio::test]
    async fn test_get_1hour_prices() {
        let server = serve("/historical-chart/1hour", &[("symbol", "AAPL")], 200, bar()).await;
        let got = client(&server)
            .charts()
            .get_1hour_prices("AAPL", None, None)
            .await
            .unwrap();
        assert_eq!(got[0].volume, 7);
    }

    #[tokio::test]
    async fn test_get_4hour_prices() {
        let server = serve("/historical-chart/4hour", &[("symbol", "AAPL")], 200, bar()).await;
        let got = client(&server)
            .charts()
            .get_4hour_prices("AAPL", None, None)
            .await
            .unwrap();
        assert_eq!(got[0].volume, 7);
    }

    #[tokio::test]
    async fn test_get_intraday_prices_with_date_range() {
        let params = [
            ("symbol", "AAPL"),
            ("from", "2024-01-01"),
            ("to", "2024-12-31"),
        ];
        let server = serve("/historical-chart/5min", &params, 200, bar()).await;
        let got = client(&server)
            .charts()
            .get_intraday_prices(
                "AAPL",
                Timeframe::FiveMinutes,
                Some("2024-01-01"),
                Some("2024-12-31"),
            )
            .await
            .unwrap();
        assert_eq!(got[0].volume, 7);
    }

    #[tokio::test]
    async fn test_get_historical_dividends() {
        let server = serve(
            "/historical-price-full/stock_dividend/AAPL",
            &[],
            200,
            json!([{"date": "2024-01-02", "label": "x", "adjDividend": 0.5, "dividend": 0.5}]),
        )
        .await;
        let got = client(&server)
            .charts()
            .get_historical_dividends("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].dividend, 0.5);
    }

    #[tokio::test]
    async fn test_get_stock_splits() {
        let server = serve(
            "/historical-price-full/stock_split/AAPL",
            &[],
            200,
            json!([{"date": "2024-01-02", "label": "x", "numerator": 4.0, "denominator": 1.0}]),
        )
        .await;
        let got = client(&server)
            .charts()
            .get_stock_splits("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].numerator, 4.0);
    }

    #[tokio::test]
    async fn test_get_survivor_bias_free_eod() {
        let server = serve(
            "/batch-request-end-of-day-prices",
            &[("date", "2024-01-02")],
            200,
            eod(),
        )
        .await;
        let got = client(&server)
            .charts()
            .get_survivor_bias_free_eod("2024-01-02")
            .await
            .unwrap();
        assert_eq!(got[0].volume, 7);
    }

    #[tokio::test]
    async fn test_empty_symbol() {
        let server = serve(
            "/historical-price-eod/full",
            &[("symbol", "")],
            200,
            json!([]),
        )
        .await;
        let got = client(&server)
            .charts()
            .get_historical_prices("", None, None)
            .await
            .unwrap();
        assert!(got.is_empty());
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let body = json!({"Error Message": "Invalid API KEY."});
        let server = serve("/historical-price-eod/full", &[], 401, body).await;
        let result = client(&server)
            .charts()
            .get_historical_prices("AAPL", None, None)
            .await;
        assert!(result.is_err());
    }

    #[test]
    fn test_new() {
        let client = FmpClient::builder().api_key("test_key").build().unwrap();
        let _ = Charts::new(client);
    }
}
