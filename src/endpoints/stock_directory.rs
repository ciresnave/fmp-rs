//! Stock directory and screener endpoints

use crate::client::FmpClient;
use crate::error::Result;
use crate::models::company::{StockScreenerResult, TradableSymbol};
use serde::Serialize;

/// Stock directory API endpoints
pub struct StockDirectory {
    client: FmpClient,
}

/// Stock screener criteria
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenerCriteria {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_cap_more_than: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_cap_lower_than: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_more_than: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_lower_than: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beta_more_than: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beta_lower_than: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume_more_than: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume_lower_than: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dividend_more_than: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dividend_lower_than: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_etf: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_actively_trading: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sector: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

impl StockDirectory {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Screen stocks based on various criteria
    ///
    /// # Arguments
    /// * `criteria` - Screening criteria to filter stocks
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::{FmpClient, endpoints::ScreenerCriteria};
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let mut criteria = ScreenerCriteria::default();
    /// criteria.market_cap_more_than = Some(10_000_000_000); // $10B+
    /// criteria.beta_lower_than = Some(1.5);
    /// criteria.is_etf = Some(false);
    /// criteria.is_actively_trading = Some(true);
    /// criteria.limit = Some(100);
    ///
    /// let results = client.stock_directory().screen_stocks(&criteria).await?;
    /// for stock in results.iter().take(10) {
    ///     println!("{}: {} - ${:.2}B market cap",
    ///         stock.symbol,
    ///         stock.company_name,
    ///         stock.market_cap.unwrap_or(0.0) / 1_000_000_000.0);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn screen_stocks(
        &self,
        criteria: &ScreenerCriteria,
    ) -> Result<Vec<StockScreenerResult>> {
        self.client.get_keyed("stock-screener", criteria).await
    }

    /// Get list of all available traded symbols
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let symbols = client.stock_directory().get_tradable_symbols().await?;
    /// println!("Total tradable symbols: {}", symbols.len());
    /// for symbol in symbols.iter().take(10) {
    ///     println!("{}: {}", symbol.symbol, symbol.name);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_tradable_symbols(&self) -> Result<Vec<TradableSymbol>> {
        self.client.get_keyed("available-traded/list", &()).await
    }

    /// Get symbols by exchange
    ///
    /// # Arguments
    /// * `exchange` - Exchange code (e.g., "NASDAQ", "NYSE")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let symbols = client.stock_directory().get_symbols_by_exchange("NASDAQ").await?;
    /// println!("NASDAQ symbols: {}", symbols.len());
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_symbols_by_exchange(&self, exchange: &str) -> Result<Vec<TradableSymbol>> {
        self.client
            .get_keyed(&format!("symbol/{}", exchange), &())
            .await
    }

    /// Get list of all ETFs
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let etfs = client.stock_directory().get_etf_list().await?;
    /// println!("Total ETFs: {}", etfs.len());
    /// for etf in etfs.iter().take(10) {
    ///     println!("{}: {}", etf.symbol, etf.name);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_etf_list(&self) -> Result<Vec<TradableSymbol>> {
        self.client.get_keyed("etf/list", &()).await
    }

    /// Check if symbol is available/valid
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol to check
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let symbols = client.stock_directory().is_symbol_available("AAPL").await?;
    /// if !symbols.is_empty() {
    ///     println!("AAPL is available: {}", symbols[0].name);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn is_symbol_available(&self, symbol: &str) -> Result<Vec<TradableSymbol>> {
        self.client
            .get_keyed(&format!("symbol/available-{}", symbol), &())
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

    #[test]
    fn test_new() {
        let client = FmpClient::builder().api_key("test_key").build().unwrap();
        let _ = StockDirectory::new(client);
    }

    #[test]
    fn test_screener_criteria_default() {
        let criteria = ScreenerCriteria::default();
        assert!(criteria.market_cap_more_than.is_none());
        assert!(criteria.is_etf.is_none());
    }

    #[test]
    fn test_screener_criteria_builder() {
        let criteria = ScreenerCriteria {
            market_cap_more_than: Some(1_000_000_000),
            beta_lower_than: Some(1.5),
            is_actively_trading: Some(true),
            ..Default::default()
        };

        assert_eq!(criteria.market_cap_more_than, Some(1_000_000_000));
        assert_eq!(criteria.beta_lower_than, Some(1.5));
        assert_eq!(criteria.is_actively_trading, Some(true));
    }

    #[tokio::test]
    async fn test_screen_stocks() {
        let server = serve(
            "/stock-screener",
            &[
                ("marketCapMoreThan", "10"),
                ("isEtf", "false"),
                ("limit", "5"),
            ],
            200,
            json!([{"symbol": "AAPL", "companyName": "Apple Inc."}]),
        )
        .await;
        let got = client(&server)
            .stock_directory()
            .screen_stocks(&ScreenerCriteria {
                market_cap_more_than: Some(10),
                is_etf: Some(false),
                limit: Some(5),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(got[0].company_name, "Apple Inc.");
    }

    #[tokio::test]
    async fn test_get_tradable_symbols() {
        let server = serve(
            "/available-traded/list",
            &[],
            200,
            json!([{"symbol": "AAPL", "name": "Apple Inc."}]),
        )
        .await;
        let got = client(&server)
            .stock_directory()
            .get_tradable_symbols()
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_symbols_by_exchange() {
        let server = serve(
            "/symbol/NASDAQ",
            &[],
            200,
            json!([{"symbol": "AAPL", "name": "Apple Inc."}]),
        )
        .await;
        let got = client(&server)
            .stock_directory()
            .get_symbols_by_exchange("NASDAQ")
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_etf_list() {
        let server = serve("/etf/list", &[], 200, json!([])).await;
        let got = client(&server)
            .stock_directory()
            .get_etf_list()
            .await
            .unwrap();
        assert!(got.is_empty());
    }

    #[tokio::test]
    async fn test_is_symbol_available() {
        let server = serve(
            "/symbol/available-AAPL",
            &[],
            200,
            json!([{"symbol": "AAPL", "name": "Apple Inc."}]),
        )
        .await;
        let got = client(&server)
            .stock_directory()
            .is_symbol_available("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let body = json!({"Error Message": "Invalid API KEY."});
        let server = serve("/available-traded/list", &[], 401, body).await;
        let result = client(&server)
            .stock_directory()
            .get_tradable_symbols()
            .await;
        assert!(result.is_err());
    }
}
