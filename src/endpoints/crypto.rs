//! Cryptocurrency endpoints

use crate::{
    client::FmpClient,
    error::Result,
    models::crypto::{CryptoHistorical, CryptoIntraday, CryptoQuote, CryptoSymbol},
};
use serde::{Deserialize, Serialize};

/// Crypto API endpoints
pub struct Crypto {
    client: FmpClient,
}

impl Crypto {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get list of available cryptocurrencies
    ///
    /// Returns all available cryptocurrency symbols and their information.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let cryptos = client.crypto().get_crypto_list().await?;
    /// for crypto in cryptos.iter().take(10) {
    ///     println!("{}: {}", crypto.symbol, crypto.name.as_deref().unwrap_or("N/A"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_crypto_list(&self) -> Result<Vec<CryptoSymbol>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/symbol/available-cryptocurrencies");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get real-time cryptocurrency quote
    ///
    /// Returns current price and market data for a cryptocurrency.
    ///
    /// # Arguments
    /// * `symbol` - Crypto symbol (e.g., "BTCUSD", "ETHUSD")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let quote = client.crypto().get_crypto_quote("BTCUSD").await?;
    /// if let Some(q) = quote.first() {
    ///     println!("BTC Price: ${:.2}", q.price.unwrap_or(0.0));
    ///     println!("24h Change: {:+.2}%", q.changes_percentage.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_crypto_quote(&self, symbol: &str) -> Result<Vec<CryptoQuote>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url(&format!("/quote/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get historical cryptocurrency prices
    ///
    /// Returns daily historical price data for a cryptocurrency.
    ///
    /// # Arguments
    /// * `symbol` - Crypto symbol (e.g., "BTCUSD")
    /// * `from` - Start date (optional, format: YYYY-MM-DD)
    /// * `to` - End date (optional, format: YYYY-MM-DD)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let history = client.crypto().get_crypto_historical("BTCUSD", None, None).await?;
    /// for day in history.iter().take(5) {
    ///     println!("{}: ${:.2} (Vol: {})", day.date, day.close, day.volume);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_crypto_historical(
        &self,
        symbol: &str,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<CryptoHistorical>> {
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
            .build_url(&format!("/historical-price-full/{}", symbol));

        #[derive(Deserialize)]
        struct Response {
            historical: Vec<CryptoHistorical>,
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

    /// Get intraday cryptocurrency prices
    ///
    /// Returns intraday price data at various intervals (1min, 5min, 15min, 30min, 1hour, 4hour).
    ///
    /// # Arguments
    /// * `symbol` - Crypto symbol (e.g., "BTCUSD")
    /// * `interval` - Time interval ("1min", "5min", "15min", "30min", "1hour", "4hour")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let intraday = client.crypto().get_crypto_intraday("BTCUSD", "5min").await?;
    /// for tick in intraday.iter().take(10) {
    ///     println!("{}: ${:.2}", tick.date, tick.close);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_crypto_intraday(
        &self,
        symbol: &str,
        interval: &str,
    ) -> Result<Vec<CryptoIntraday>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/historical-chart/{}/{}", interval, symbol));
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
        json!({"date": date, "open": 2000.0, "high": 2010.0, "low": 1990.0,
               "close": 2005.5, "volume": 1000.0})
    }

    #[tokio::test]
    async fn test_get_crypto_list() {
        let server = serve(
            "/symbol/available-cryptocurrencies",
            200,
            json!([{"symbol": "BTCUSD", "name": "Bitcoin"}]),
        )
        .await;
        let list = client(&server).crypto().get_crypto_list().await.unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].symbol, "BTCUSD");
    }

    #[tokio::test]
    async fn test_get_crypto_quote() {
        for symbol in ["BTCUSD", "ETHUSD", "ADAUSD"] {
            let server = serve(
                &format!("/quote/{symbol}"),
                200,
                json!([{"symbol": symbol, "price": 2005.5, "changesPercentage": 0.5}]),
            )
            .await;
            let quotes = client(&server)
                .crypto()
                .get_crypto_quote(symbol)
                .await
                .unwrap();
            assert_eq!(quotes[0].symbol, symbol);
            assert_eq!(quotes[0].price, Some(2005.5));
            assert_eq!(quotes[0].changes_percentage, Some(0.5));
        }
    }

    #[tokio::test]
    async fn test_get_crypto_historical() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/historical-price-full/BTCUSD"))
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
            .crypto()
            .get_crypto_historical("BTCUSD", None, None)
            .await
            .unwrap();
        assert_eq!(history[0].date, "2024-01-02");
        assert_eq!(history[0].close, 2005.5);
    }

    #[tokio::test]
    async fn test_crypto_historical_with_dates() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/historical-price-full/BTCUSD"))
            .and(query_param("from", "2024-01-01"))
            .and(query_param("to", "2024-01-31"))
            .and(query_param("apikey", "test_key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"historical": []})))
            .expect(1)
            .mount(&server)
            .await;
        let history = client(&server)
            .crypto()
            .get_crypto_historical("BTCUSD", Some("2024-01-01"), Some("2024-01-31"))
            .await
            .unwrap();
        assert!(history.is_empty());
    }

    #[tokio::test]
    async fn test_get_crypto_intraday() {
        for interval in ["1min", "5min", "15min", "1hour"] {
            let server = serve(
                &format!("/historical-chart/{interval}/BTCUSD"),
                200,
                json!([candle("2024-01-02 10:00:00")]),
            )
            .await;
            let ticks = client(&server)
                .crypto()
                .get_crypto_intraday("BTCUSD", interval)
                .await
                .unwrap();
            assert_eq!(ticks[0].close, 2005.5);
        }
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let server = serve(
            "/symbol/available-cryptocurrencies",
            401,
            json!({"Error Message": "Invalid API KEY."}),
        )
        .await;
        let result = client(&server).crypto().get_crypto_list().await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_invalid_symbol() {
        let server = serve("/quote/INVALIDCRYPTO123", 200, json!([])).await;
        let quotes = client(&server)
            .crypto()
            .get_crypto_quote("INVALIDCRYPTO123")
            .await
            .unwrap();
        assert!(quotes.is_empty());
    }
}
