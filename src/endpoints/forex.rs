//! Forex (foreign exchange) endpoints

use crate::{
    client::FmpClient,
    error::Result,
    models::crypto::{ForexHistorical, ForexIntraday, ForexPair, ForexQuote},
};
use serde::Serialize;

/// Forex API endpoints
pub struct Forex {
    client: FmpClient,
}

impl Forex {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get list of available forex pairs
    ///
    /// Returns all available forex currency pairs.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let pairs = client.forex().get_forex_list().await?;
    /// for pair in pairs.iter().take(10) {
    ///     println!("{}: {}", pair.symbol, pair.name.as_deref().unwrap_or("N/A"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_forex_list(&self) -> Result<Vec<ForexPair>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url("/symbol/available-forex-currency-pairs");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get real-time forex quote
    ///
    /// Returns current exchange rate for a forex pair.
    ///
    /// # Arguments
    /// * `pair` - Forex pair (e.g., "EURUSD", "GBPUSD")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let quote = client.forex().get_forex_quote("EURUSD").await?;
    /// if let Some(q) = quote.first() {
    ///     println!("EUR/USD: {:.5}", q.price.unwrap_or(0.0));
    ///     println!("Change: {:+.2}%", q.changes_percentage.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_forex_quote(&self, pair: &str) -> Result<Vec<ForexQuote>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url(&format!("/quote/{}", pair));
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get historical forex rates
    ///
    /// Returns daily historical exchange rates for a forex pair.
    ///
    /// # Arguments
    /// * `pair` - Forex pair (e.g., "EURUSD")
    /// * `from` - Start date (optional, format: YYYY-MM-DD)
    /// * `to` - End date (optional, format: YYYY-MM-DD)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let history = client.forex().get_forex_historical("EURUSD", None, None).await?;
    /// for day in history.iter().take(5) {
    ///     println!("{}: {:.5}", day.date, day.close);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_forex_historical(
        &self,
        pair: &str,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<ForexHistorical>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/historical-price-full/{}", pair));

        #[derive(serde::Deserialize)]
        struct Response {
            historical: Vec<ForexHistorical>,
        }

        let response: Response = self
            .client
            .get_with_query(
                &url,
                &Query {
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await?;

        Ok(response.historical)
    }

    /// Get intraday forex rates
    ///
    /// Returns intraday exchange rate data at various intervals.
    ///
    /// # Arguments
    /// * `pair` - Forex pair (e.g., "EURUSD")
    /// * `interval` - Time interval ("1min", "5min", "15min", "30min", "1hour", "4hour")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let intraday = client.forex().get_forex_intraday("EURUSD", "5min").await?;
    /// for tick in intraday.iter().take(10) {
    ///     println!("{}: {:.5}", tick.date, tick.close);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_forex_intraday(
        &self,
        pair: &str,
        interval: &str,
    ) -> Result<Vec<ForexIntraday>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/historical-chart/{}/{}", interval, pair));
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }
}

#[cfg(test)]
mod tests {
    //! Every body here is SYNTHETIC (built from the model fields, not recorded):
    //! these tests check request paths, parameters and decoding, not FMP's real shapes.
    use super::*;
    use serde_json::{json, Value};
    use wiremock::matchers::{method, path, query_param, query_param_is_missing};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    async fn serve(route: &str, status: u16, body: Value) -> MockServer {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(route))
            .and(query_param("apikey", "test_key"))
            .respond_with(ResponseTemplate::new(status).set_body_json(body))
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

    fn candle(date: &str) -> Value {
        json!({"date": date, "open": 1.1, "high": 1.2, "low": 1.0, "close": 1.15})
    }

    #[tokio::test]
    async fn test_get_forex_list() {
        let server = serve(
            "/symbol/available-forex-currency-pairs",
            200,
            json!([{"symbol": "EURUSD", "name": "EUR/USD"}]),
        )
        .await;
        let pairs = client(&server).forex().get_forex_list().await.unwrap();
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0].symbol, "EURUSD");
    }

    #[tokio::test]
    async fn test_get_forex_quote() {
        for pair in ["EURUSD", "GBPUSD", "USDJPY"] {
            let server = serve(
                &format!("/quote/{pair}"),
                200,
                json!([{"symbol": pair, "price": 1.25, "changesPercentage": 0.5}]),
            )
            .await;
            let quotes = client(&server).forex().get_forex_quote(pair).await.unwrap();
            assert_eq!(quotes[0].symbol, pair);
            assert_eq!(quotes[0].price, Some(1.25));
            assert_eq!(quotes[0].changes_percentage, Some(0.5));
        }
    }

    #[tokio::test]
    async fn test_get_forex_historical() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/historical-price-full/EURUSD"))
            .and(query_param_is_missing("from"))
            .and(query_param_is_missing("to"))
            .and(query_param("apikey", "test_key"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"historical": [candle("2024-01-02")]})),
            )
            .expect(1)
            .mount(&server)
            .await;
        let history = client(&server)
            .forex()
            .get_forex_historical("EURUSD", None, None)
            .await
            .unwrap();
        assert_eq!(history[0].date, "2024-01-02");
        assert_eq!(history[0].close, 1.15);
    }

    #[tokio::test]
    async fn test_forex_historical_with_dates() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/historical-price-full/EURUSD"))
            .and(query_param("from", "2024-01-01"))
            .and(query_param("to", "2024-01-31"))
            .and(query_param("apikey", "test_key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"historical": []})))
            .expect(1)
            .mount(&server)
            .await;
        let history = client(&server)
            .forex()
            .get_forex_historical("EURUSD", Some("2024-01-01"), Some("2024-01-31"))
            .await
            .unwrap();
        assert!(history.is_empty());
    }

    #[tokio::test]
    async fn test_get_forex_intraday() {
        for interval in ["1min", "5min", "15min", "1hour"] {
            let server = serve(
                &format!("/historical-chart/{interval}/EURUSD"),
                200,
                json!([candle("2024-01-02 10:00:00")]),
            )
            .await;
            let ticks = client(&server)
                .forex()
                .get_forex_intraday("EURUSD", interval)
                .await
                .unwrap();
            assert_eq!(ticks[0].close, 1.15);
        }
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let server = serve(
            "/symbol/available-forex-currency-pairs",
            401,
            json!({"Error Message": "Invalid API KEY."}),
        )
        .await;
        let result = client(&server).forex().get_forex_list().await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_invalid_pair() {
        let server = serve("/quote/INVALIDPAIR123", 200, json!([])).await;
        let quotes = client(&server)
            .forex()
            .get_forex_quote("INVALIDPAIR123")
            .await
            .unwrap();
        assert!(quotes.is_empty());
    }
}
