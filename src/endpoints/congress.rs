//! Congressional and insider trading endpoints

use crate::{
    client::FmpClient,
    error::Result,
    models::congress::{
        CongressionalSummary, CongressionalTrade, InsiderOwnership, InsiderRoster, InsiderStats,
        InsiderTrade,
    },
};
use serde::Serialize;

/// Congressional and Insider Trading API endpoints
pub struct Congress {
    client: FmpClient,
}

impl Congress {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get congressional trading data (House and Senate)
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (optional, if None returns all congressional trades)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let congress = client.congress();
    ///
    /// // Get all congressional trades
    /// let all_trades = congress.get_congressional_trades(None).await?;
    ///
    /// // Get congressional trades for a specific stock
    /// let aapl_trades = congress.get_congressional_trades(Some("AAPL")).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_congressional_trades(
        &self,
        symbol: Option<&str>,
    ) -> Result<Vec<CongressionalTrade>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            symbol: Option<&'a str>,
        }

        let url = self.client.build_url("/v4/senate-trading");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                    symbol,
                },
            )
            .await
    }

    /// Get House of Representatives trading data
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let congress = client.congress();
    /// let house_trades = congress.get_house_trades(Some("TSLA")).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_house_trades(&self, symbol: Option<&str>) -> Result<Vec<CongressionalTrade>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            symbol: Option<&'a str>,
        }

        let url = self.client.build_url("/v4/senate-trading-rss");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                    symbol,
                },
            )
            .await
    }

    /// Get insider trading transactions for a company
    ///
    /// # Arguments
    /// * `symbol` - Company stock symbol
    /// * `page` - Page number (optional, defaults to 0)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let congress = client.congress();
    /// let insider_trades = congress.get_insider_trades("AAPL", Some(0)).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_insider_trades(
        &self,
        symbol: &str,
        page: Option<i32>,
    ) -> Result<Vec<InsiderTrade>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            page: Option<i32>,
        }

        let url = self.client.build_url("/v4/insider-trading");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    apikey: self.client.api_key(),
                    page,
                },
            )
            .await
    }

    /// Get insider trading statistics for a company
    ///
    /// # Arguments
    /// * `symbol` - Company stock symbol
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let congress = client.congress();
    /// let insider_stats = congress.get_insider_stats("MSFT").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_insider_stats(&self, symbol: &str) -> Result<Vec<InsiderStats>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url("/v4/insider-trading-transaction-type");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get insider roster (list of insiders for a company)
    ///
    /// # Arguments
    /// * `symbol` - Company stock symbol
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let congress = client.congress();
    /// let insiders = congress.get_insider_roster("GOOGL").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_insider_roster(&self, symbol: &str) -> Result<Vec<InsiderRoster>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url("/v4/mapper-cik-company");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get congressional trading summary by representative
    ///
    /// # Arguments
    /// * `representative` - Name of representative (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let congress = client.congress();
    ///
    /// // Get all congressional summaries
    /// let all_summaries = congress.get_congressional_summary(None).await?;
    ///
    /// // Get specific representative
    /// let pelosi_summary = congress.get_congressional_summary(Some("Nancy Pelosi")).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_congressional_summary(
        &self,
        representative: Option<&str>,
    ) -> Result<Vec<CongressionalSummary>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            representative: Option<&'a str>,
        }

        let url = self.client.build_url("/v4/senate-disclosure");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                    representative,
                },
            )
            .await
    }

    /// Get insider ownership summary for a company
    ///
    /// # Arguments
    /// * `symbol` - Company stock symbol
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let congress = client.congress();
    /// let ownership = congress.get_insider_ownership("NVDA").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_insider_ownership(&self, symbol: &str) -> Result<Vec<InsiderOwnership>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url("/v4/insider-trading-statistics");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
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

    #[tokio::test]
    async fn test_get_congressional_trades() {
        let server = serve("/v4/senate-trading", &[], 200, json!([{"ticker": "AAPL"}])).await;
        let got = client(&server)
            .congress()
            .get_congressional_trades(None)
            .await
            .unwrap();
        assert_eq!(got[0].ticker.as_deref(), Some("AAPL"));
    }

    #[tokio::test]
    async fn test_get_congressional_trades_by_symbol() {
        let server = serve(
            "/v4/senate-trading",
            &[("symbol", "AAPL")],
            200,
            json!([{"ticker": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .congress()
            .get_congressional_trades(Some("AAPL"))
            .await
            .unwrap();
        assert_eq!(got[0].ticker.as_deref(), Some("AAPL"));
    }

    #[tokio::test]
    async fn test_get_house_trades() {
        let server = serve(
            "/v4/senate-trading-rss",
            &[("symbol", "AAPL")],
            200,
            json!([{"ticker": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .congress()
            .get_house_trades(Some("AAPL"))
            .await
            .unwrap();
        assert_eq!(got[0].ticker.as_deref(), Some("AAPL"));
    }

    #[tokio::test]
    async fn test_get_insider_trades() {
        let server = serve(
            "/v4/insider-trading",
            &[("symbol", "AAPL"), ("page", "2")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .congress()
            .get_insider_trades("AAPL", Some(2))
            .await
            .unwrap();
        assert_eq!(got[0].symbol.as_deref(), Some("AAPL"));
    }

    #[tokio::test]
    async fn test_get_insider_stats() {
        let server = serve(
            "/v4/insider-trading-transaction-type",
            &[("symbol", "AAPL")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .congress()
            .get_insider_stats("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].symbol.as_deref(), Some("AAPL"));
    }

    #[tokio::test]
    async fn test_get_insider_roster() {
        let server = serve(
            "/v4/mapper-cik-company",
            &[("symbol", "AAPL")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .congress()
            .get_insider_roster("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].symbol.as_deref(), Some("AAPL"));
    }

    #[tokio::test]
    async fn test_get_congressional_summary() {
        let server = serve(
            "/v4/senate-disclosure",
            &[],
            200,
            json!([{"representative": "A B"}]),
        )
        .await;
        let got = client(&server)
            .congress()
            .get_congressional_summary(None)
            .await
            .unwrap();
        assert_eq!(got[0].representative.as_deref(), Some("A B"));
    }

    #[tokio::test]
    async fn test_get_congressional_summary_specific() {
        let server = serve(
            "/v4/senate-disclosure",
            &[("representative", "A B")],
            200,
            json!([{"representative": "A B"}]),
        )
        .await;
        let got = client(&server)
            .congress()
            .get_congressional_summary(Some("A B"))
            .await
            .unwrap();
        assert_eq!(got[0].representative.as_deref(), Some("A B"));
    }

    #[tokio::test]
    async fn test_get_insider_ownership() {
        let server = serve(
            "/v4/insider-trading-statistics",
            &[("symbol", "AAPL")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .congress()
            .get_insider_ownership("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].symbol.as_deref(), Some("AAPL"));
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let body = json!({"Error Message": "Invalid API KEY."});
        let server = serve("/v4/insider-trading-transaction-type", &[], 401, body).await;
        let result = client(&server).congress().get_insider_stats("AAPL").await;
        assert!(result.is_err());
    }

    #[test]
    fn test_new() {
        let client = FmpClient::builder().api_key("test_key").build().unwrap();
        let _congress = Congress::new(client);
    }

    // Model serialization tests
    #[test]
    fn test_congressional_trade_serialization() {
        let trade = CongressionalTrade {
            representative: Some("John Doe".to_string()),
            transaction_date: Some("2024-01-15".to_string()),
            ticker: Some("AAPL".to_string()),
            company: Some("Apple Inc".to_string()),
            transaction: Some("Purchase".to_string()),
            amount: Some("$1,001 - $15,000".to_string()),
            party: Some("Democrat".to_string()),
            state: Some("CA".to_string()),
            chamber: Some("House".to_string()),
            asset_type: Some("Stock".to_string()),
            filing_date: Some("2024-01-30".to_string()),
            disclosure_period: Some("2024-Q1".to_string()),
            transaction_id: Some("T123456".to_string()),
            owner: Some("Self".to_string()),
        };

        let json = serde_json::to_string(&trade).unwrap();
        let deserialized: CongressionalTrade = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.representative, trade.representative);
        assert_eq!(deserialized.ticker, trade.ticker);
    }

    #[test]
    fn test_insider_trade_serialization() {
        let trade = InsiderTrade {
            symbol: Some("MSFT".to_string()),
            company_name: Some("Microsoft Corporation".to_string()),
            filing_date: Some("2024-01-15".to_string()),
            transaction_date: Some("2024-01-10".to_string()),
            reporting_name: Some("Satya Nadella".to_string()),
            title: Some("Chief Executive Officer".to_string()),
            transaction_type: Some("P".to_string()),
            securities_transacted: Some(1000.0),
            price: Some(375.50),
            transaction_value: Some(375500.0),
            securities_owned: Some(250000.0),
            form_type: Some("4".to_string()),
            cik: Some("0000789019".to_string()),
            accession_number: Some("0001234567890123456789".to_string()),
            is_director: Some(true),
            is_officer: Some(true),
            is_ten_percent_owner: Some(false),
            ownership_type: Some("D".to_string()),
        };

        let json = serde_json::to_string(&trade).unwrap();
        let deserialized: InsiderTrade = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.symbol, trade.symbol);
        assert_eq!(deserialized.reporting_name, trade.reporting_name);
    }
}
