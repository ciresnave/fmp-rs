//! Indexes endpoints

use crate::{
    client::FmpClient,
    error::Result,
    models::indexes::{IndexConstituent, IndexHistorical, IndexQuote, IndexSymbol},
};
use serde::{Deserialize, Serialize};

/// Indexes API endpoints
pub struct Indexes {
    client: FmpClient,
}

impl Indexes {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get list of available market indexes
    ///
    /// Returns all available market index symbols (S&P 500, Nasdaq, Dow Jones, etc.).
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let indexes = client.indexes().get_index_list().await?;
    /// for index in indexes.iter().take(10) {
    ///     println!("{}: {}", index.symbol, index.name.as_deref().unwrap_or("N/A"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_index_list(&self) -> Result<Vec<IndexSymbol>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/symbol/available-indexes");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get real-time index quote
    ///
    /// Returns current level and market data for an index.
    ///
    /// # Arguments
    /// * `symbol` - Index symbol (e.g., "^GSPC" for S&P 500, "^DJI" for Dow Jones)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let quote = client.indexes().get_index_quote("^GSPC").await?;
    /// if let Some(q) = quote.first() {
    ///     println!("S&P 500: {:.2}", q.price.unwrap_or(0.0));
    ///     println!("Change: {:+.2}%", q.changes_percentage.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_index_quote(&self, symbol: &str) -> Result<Vec<IndexQuote>> {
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

    /// Get historical index data
    ///
    /// Returns daily historical data for an index.
    ///
    /// # Arguments
    /// * `symbol` - Index symbol (e.g., "^GSPC")
    /// * `from` - Start date (optional, format: YYYY-MM-DD)
    /// * `to` - End date (optional, format: YYYY-MM-DD)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let history = client.indexes().get_index_historical("^GSPC", None, None).await?;
    /// for day in history.iter().take(5) {
    ///     println!("{}: {:.2}", day.date, day.close);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_index_historical(
        &self,
        symbol: &str,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<IndexHistorical>> {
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
            historical: Vec<IndexHistorical>,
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

    /// Get index constituents
    ///
    /// Returns all component stocks that make up an index (e.g., S&P 500 companies).
    ///
    /// # Arguments
    /// * `symbol` - Index symbol (e.g., "^GSPC" for S&P 500 constituents)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let constituents = client.indexes().get_index_constituents("^GSPC").await?;
    /// println!("S&P 500 has {} components", constituents.len());
    /// for stock in constituents.iter().take(10) {
    ///     println!("{}: {} ({})",
    ///         stock.symbol,
    ///         stock.name.as_deref().unwrap_or("N/A"),
    ///         stock.sector.as_deref().unwrap_or("N/A"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_index_constituents(&self, symbol: &str) -> Result<Vec<IndexConstituent>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url(&format!("{}_constituent", symbol));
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
    async fn test_get_index_list() {
        let server = serve(
            "/symbol/available-indexes",
            200,
            json!([{"symbol": "^GSPC", "name": "S&P 500"}]),
        )
        .await;
        let list = client(&server).indexes().get_index_list().await.unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].symbol, "^GSPC");
    }

    #[tokio::test]
    async fn test_get_index_quote() {
        for symbol in ["^GSPC", "^IXIC", "^DJI"] {
            let server = serve(
                &format!("/quote/{}", symbol.replace('^', "%5E")),
                200,
                json!([{"symbol": symbol, "price": 2005.5, "changesPercentage": 0.5}]),
            )
            .await;
            let quotes = client(&server)
                .indexes()
                .get_index_quote(symbol)
                .await
                .unwrap();
            assert_eq!(quotes[0].symbol, symbol);
            assert_eq!(quotes[0].price, Some(2005.5));
            assert_eq!(quotes[0].changes_percentage, Some(0.5));
        }
    }

    #[tokio::test]
    async fn test_get_index_historical() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/historical-price-full/%5EGSPC"))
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
            .indexes()
            .get_index_historical("^GSPC", None, None)
            .await
            .unwrap();
        assert_eq!(history[0].date, "2024-01-02");
        assert_eq!(history[0].close, 2005.5);
    }

    #[tokio::test]
    async fn test_index_historical_with_dates() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/historical-price-full/%5EGSPC"))
            .and(query_param("from", "2024-01-01"))
            .and(query_param("to", "2024-01-31"))
            .and(query_param("apikey", "test_key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"historical": []})))
            .expect(1)
            .mount(&server)
            .await;
        let history = client(&server)
            .indexes()
            .get_index_historical("^GSPC", Some("2024-01-01"), Some("2024-01-31"))
            .await
            .unwrap();
        assert!(history.is_empty());
    }

    /// Pins the current path (`{symbol}_constituent`); not verified against FMP.
    #[tokio::test]
    async fn test_get_index_constituents() {
        for name in ["sp500", "dowjones"] {
            let server = serve(
                &format!("/{name}_constituent"),
                200,
                json!([{"symbol": "AAPL", "subSector": "Hardware"}]),
            )
            .await;
            let members = client(&server)
                .indexes()
                .get_index_constituents(name)
                .await
                .unwrap();
            assert_eq!(members[0].symbol, "AAPL");
            assert_eq!(members[0].sub_sector.as_deref(), Some("Hardware"));
        }
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let server = serve(
            "/symbol/available-indexes",
            401,
            json!({"Error Message": "Invalid API KEY."}),
        )
        .await;
        let result = client(&server).indexes().get_index_list().await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_invalid_symbol() {
        let server = serve("/quote/INVALIDINDEX123", 200, json!([])).await;
        let quotes = client(&server)
            .indexes()
            .get_index_quote("INVALIDINDEX123")
            .await
            .unwrap();
        assert!(quotes.is_empty());
    }
}
