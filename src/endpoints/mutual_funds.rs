//! Mutual Funds endpoints

use crate::{client::FmpClient, error::Result, models::mutual_funds::*};
use serde::Serialize;

/// Mutual Funds API endpoints
pub struct MutualFunds {
    client: FmpClient,
}

impl MutualFunds {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Search for mutual funds
    ///
    /// Returns a list of mutual funds matching search criteria or all available funds.
    /// Useful for discovering funds by name, symbol, or category.
    ///
    /// # Arguments
    /// * `query` - Optional search term to filter funds
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let funds = client.mutual_funds().search_funds(Some("Vanguard")).await?;
    /// for fund in funds.iter().take(5) {
    ///     println!("{}: {} - AUM: ${:.1}B",
    ///         fund.symbol.as_deref().unwrap_or("N/A"),
    ///         fund.name.as_deref().unwrap_or("Unknown"),
    ///         fund.total_assets.unwrap_or(0.0) / 1_000_000_000.0);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn search_funds(&self, query: Option<&str>) -> Result<Vec<MutualFund>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            query: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/mutual_fund");
        self.client
            .get_with_query(
                &url,
                &Query {
                    query,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get mutual fund details by symbol
    ///
    /// Returns detailed information about a specific mutual fund including
    /// NAV, expense ratio, total assets, and fund characteristics.
    ///
    /// # Arguments
    /// * `symbol` - Fund symbol (e.g., "VTSAX", "FXNAX")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let fund_details = client.mutual_funds().get_fund_details("VTSAX").await?;
    /// if let Some(fund) = fund_details.first() {
    ///     println!("{}: NAV = ${:.2}, Expense Ratio = {:.2}%",
    ///         fund.name.as_deref().unwrap_or("Unknown"),
    ///         fund.nav.unwrap_or(0.0),
    ///         fund.expense_ratio.unwrap_or(0.0) * 100.0);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_fund_details(&self, symbol: &str) -> Result<Vec<MutualFund>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url(&format!("/mutual_fund/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get mutual fund historical prices
    ///
    /// Returns historical NAV (Net Asset Value) data for a mutual fund.
    /// Useful for performance analysis and trend identification.
    ///
    /// # Arguments
    /// * `symbol` - Fund symbol (e.g., "VTSAX")
    /// * `from_date` - Optional start date (YYYY-MM-DD format)
    /// * `to_date` - Optional end date (YYYY-MM-DD format)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let history = client.mutual_funds()
    ///     .get_fund_historical("VTSAX", Some("2024-01-01"), Some("2024-03-31")).await?;
    /// for price in history.iter().take(10) {
    ///     println!("{}: NAV = ${:.2} ({:+.2}%)",
    ///         price.date.as_deref().unwrap_or("N/A"),
    ///         price.nav.unwrap_or(0.0),
    ///         price.change_percent.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_fund_historical(
        &self,
        symbol: &str,
        from_date: Option<&str>,
        to_date: Option<&str>,
    ) -> Result<Vec<MutualFundHistorical>> {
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
            .build_url(&format!("/mutual_fund_historical/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    from: from_date,
                    to: to_date,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get mutual fund holdings
    ///
    /// Returns the top holdings of a mutual fund, showing what securities
    /// the fund invests in and their allocation percentages.
    ///
    /// # Arguments
    /// * `symbol` - Fund symbol (e.g., "VTSAX")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let holdings = client.mutual_funds().get_fund_holdings("VTSAX").await?;
    /// for holding in holdings.iter().take(10) {
    ///     println!("{}: {:.2}% - {}",
    ///         holding.symbol.as_deref().unwrap_or("N/A"),
    ///         holding.weight_percentage.unwrap_or(0.0),
    ///         holding.name.as_deref().unwrap_or("Unknown"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_fund_holdings(&self, symbol: &str) -> Result<Vec<MutualFundHolding>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/mutual_fund_holdings/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get mutual fund performance metrics
    ///
    /// Returns performance statistics including returns over various time periods,
    /// risk metrics (alpha, beta, Sharpe ratio), and benchmark comparisons.
    ///
    /// # Arguments
    /// * `symbol` - Fund symbol (e.g., "VTSAX")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let performance = client.mutual_funds().get_fund_performance("VTSAX").await?;
    /// if let Some(perf) = performance.first() {
    ///     println!("{}: 1Y = {:.1}%, 3Y = {:.1}%, Sharpe = {:.2}",
    ///         perf.name.as_deref().unwrap_or("Unknown"),
    ///         perf.one_year.unwrap_or(0.0),
    ///         perf.three_years.unwrap_or(0.0),
    ///         perf.sharpe_ratio.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_fund_performance(&self, symbol: &str) -> Result<Vec<MutualFundPerformance>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/mutual_fund_performance/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get mutual fund sector allocation
    ///
    /// Returns the sector breakdown of a mutual fund's holdings,
    /// showing how the fund is allocated across different industries.
    ///
    /// # Arguments
    /// * `symbol` - Fund symbol (e.g., "VTSAX")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let sectors = client.mutual_funds().get_fund_sectors("VTSAX").await?;
    /// for sector in sectors.iter().take(10) {
    ///     println!("{}: {:.1}%",
    ///         sector.sector.as_deref().unwrap_or("Unknown"),
    ///         sector.weight_percentage.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_fund_sectors(&self, symbol: &str) -> Result<Vec<MutualFundSector>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/mutual_fund_sectors/{}", symbol));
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
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path, query_param, query_param_is_missing};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn mock_client(server: &MockServer) -> FmpClient {
        FmpClient::builder()
            .api_key("test_key")
            .base_url(server.uri())
            .build()
            .unwrap()
    }

    fn create_test_client() -> FmpClient {
        FmpClient::builder().api_key("test_key").build().unwrap()
    }

    #[test]
    fn test_new() {
        let client = create_test_client();
        let _mutual_funds = MutualFunds::new(client);
        // Test passes if no panic occurs
    }

    /// SYNTHETIC body (not a recording).
    #[tokio::test]
    async fn test_search_funds_no_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/mutual_fund"))
            .and(query_param("apikey", "test_key"))
            .and(query_param_is_missing("query"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"symbol": "VTSAX", "fundFamily": "Vanguard", "expenseRatio": 0.0004, "yield": 1.3}])))
            .expect(1)
            .mount(&server)
            .await;
        let result = mock_client(&server)
            .mutual_funds()
            .search_funds(None)
            .await
            .unwrap();
        assert_eq!(result[0].fund_family.as_deref(), Some("Vanguard"));
        assert_eq!(result[0].expense_ratio, Some(0.0004));
        assert_eq!(result[0].yield_, Some(1.3));
    }

    /// SYNTHETIC body (not a recording).
    #[tokio::test]
    async fn test_search_funds_with_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/mutual_fund"))
            .and(query_param("query", "Vanguard"))
            .and(query_param("apikey", "test_key"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(
                    json!([{"symbol": "VTSAX", "name": "Vanguard Total Stock Market"}]),
                ),
            )
            .expect(1)
            .mount(&server)
            .await;
        let result = mock_client(&server)
            .mutual_funds()
            .search_funds(Some("Vanguard"))
            .await
            .unwrap();
        assert_eq!(result[0].symbol.as_deref(), Some("VTSAX"));
    }

    /// SYNTHETIC body (not a recording).
    #[tokio::test]
    async fn test_get_fund_details() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/mutual_fund/VTSAX"))
            .and(query_param("apikey", "test_key"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(
                    json!([{"symbol": "VTSAX", "nav": 120.5, "totalAssets": 1000.0}]),
                ),
            )
            .expect(1)
            .mount(&server)
            .await;
        let result = mock_client(&server)
            .mutual_funds()
            .get_fund_details("VTSAX")
            .await
            .unwrap();
        assert_eq!(result[0].nav, Some(120.5));
        assert_eq!(result[0].total_assets, Some(1000.0));
    }

    /// SYNTHETIC body (not a recording).
    #[tokio::test]
    async fn test_get_fund_historical() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/mutual_fund_historical/VTSAX"))
            .and(query_param("from", "2024-01-01"))
            .and(query_param("to", "2024-01-31"))
            .and(query_param("apikey", "test_key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"date": "2024-01-02", "nav": 115.0, "adjNav": 114.5, "changePercent": -0.5}])))
            .expect(1)
            .mount(&server)
            .await;
        let result = mock_client(&server)
            .mutual_funds()
            .get_fund_historical("VTSAX", Some("2024-01-01"), Some("2024-01-31"))
            .await
            .unwrap();
        assert_eq!(result[0].adj_nav, Some(114.5));
        assert_eq!(result[0].change_percent, Some(-0.5));
    }

    /// SYNTHETIC body (not a recording).
    #[tokio::test]
    async fn test_get_fund_holdings() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/mutual_fund_holdings/VTSAX"))
            .and(query_param("apikey", "test_key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                json!([{"symbol": "AAPL", "weightPercentage": 6.5, "sharesHeld": 1000}]),
            ))
            .expect(1)
            .mount(&server)
            .await;
        let result = mock_client(&server)
            .mutual_funds()
            .get_fund_holdings("VTSAX")
            .await
            .unwrap();
        assert_eq!(result[0].weight_percentage, Some(6.5));
        assert_eq!(result[0].shares_held, Some(1000));
    }

    /// SYNTHETIC body (not a recording).
    #[tokio::test]
    async fn test_get_fund_performance() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/mutual_fund_performance/VTSAX"))
            .and(query_param("apikey", "test_key"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(
                    json!([{"symbol": "VTSAX", "oneYear": 15.5, "sharpeRatio": 0.9}]),
                ),
            )
            .expect(1)
            .mount(&server)
            .await;
        let result = mock_client(&server)
            .mutual_funds()
            .get_fund_performance("VTSAX")
            .await
            .unwrap();
        assert_eq!(result[0].one_year, Some(15.5));
        assert_eq!(result[0].sharpe_ratio, Some(0.9));
    }

    /// SYNTHETIC body (not a recording).
    #[tokio::test]
    async fn test_get_fund_sectors() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/mutual_fund_sectors/VTSAX"))
            .and(query_param("apikey", "test_key"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!([{"sector": "Technology", "weightPercentage": 30.0}])),
            )
            .expect(1)
            .mount(&server)
            .await;
        let result = mock_client(&server)
            .mutual_funds()
            .get_fund_sectors("VTSAX")
            .await
            .unwrap();
        assert_eq!(result[0].sector.as_deref(), Some("Technology"));
        assert_eq!(result[0].weight_percentage, Some(30.0));
    }

    #[test]
    fn test_mutual_fund_models_serialization() {
        // Test MutualFund model
        let fund = MutualFund {
            symbol: Some("VTSAX".to_string()),
            name: Some("Vanguard Total Stock Market Index Fund".to_string()),
            fund_family: Some("Vanguard".to_string()),
            category: Some("Large Blend".to_string()),
            nav: Some(120.50),
            expense_ratio: Some(0.0003),
            total_assets: Some(1_400_000_000_000.0), // $1.4T
            yield_: Some(1.45),
            fund_type: Some("Index Fund".to_string()),
            investment_objective: Some("Track total stock market".to_string()),
            previous_nav: Some(120.25),
            change: Some(0.25),
            change_percent: Some(0.21),
            minimum_investment: Some(3000.0),
            inception_date: Some("2000-11-13".to_string()),
            manager_name: Some("Vanguard Equity Investment Group".to_string()),
            currency: Some("USD".to_string()),
            exchange: Some("NASDAQ".to_string()),
            last_updated: Some("2024-01-15".to_string()),
        };

        let json = serde_json::to_string(&fund).unwrap();
        let deserialized: MutualFund = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.symbol, Some("VTSAX".to_string()));
        assert_eq!(deserialized.nav, Some(120.50));

        // Test MutualFundPerformance model
        let performance = MutualFundPerformance {
            symbol: Some("VTSAX".to_string()),
            name: Some("Vanguard Total Stock Market".to_string()),
            one_day: Some(-0.15),
            one_week: Some(1.25),
            one_month: Some(2.80),
            three_months: Some(8.45),
            ytd: Some(12.30),
            one_year: Some(15.75),
            three_years: Some(10.20),
            five_years: Some(11.85),
            ten_years: Some(12.45),
            since_inception: Some(9.95),
            standard_deviation: Some(14.85),
            sharpe_ratio: Some(0.95),
            alpha: Some(0.15),
            beta: Some(0.98),
            r_squared: Some(0.995),
            tracking_error: Some(0.05),
            information_ratio: Some(0.25),
            benchmark: Some("VTI".to_string()),
            six_months: Some(6.75),
            date: Some("2024-01-15".to_string()),
        };

        let json = serde_json::to_string(&performance).unwrap();
        let deserialized: MutualFundPerformance = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.one_year, Some(15.75));
        assert_eq!(deserialized.sharpe_ratio, Some(0.95));
    }

    #[test]
    fn test_fund_holdings_model() {
        let holding = MutualFundHolding {
            symbol: Some("AAPL".to_string()),
            name: Some("Apple Inc.".to_string()),
            sector: Some("Technology".to_string()),
            industry: Some("Consumer Electronics".to_string()),
            country: Some("United States".to_string()),
            weight_percentage: Some(7.25),
            market_value: Some(125_000_000.0),
            shares_held: Some(675_000),
            asset_type: Some("Common Stock".to_string()),
            cusip: Some("037833100".to_string()),
            isin: Some("US0378331005".to_string()),
            date: Some("2024-01-15".to_string()),
        };

        // Verify all fields are accessible and serializable
        assert_eq!(holding.symbol, Some("AAPL".to_string()));
        assert_eq!(holding.weight_percentage, Some(7.25));
        assert_eq!(holding.sector, Some("Technology".to_string()));

        let json = serde_json::to_string(&holding).unwrap();
        let deserialized: MutualFundHolding = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.symbol, Some("AAPL".to_string()));
    }

    #[test]
    fn test_date_range_validation() {
        // Test that date parameters are properly formatted
        let start_date = "2024-01-01";
        let end_date = "2024-12-31";

        // These should be valid ISO date formats
        assert!(jiff::civil::Date::strptime("%Y-%m-%d", start_date).is_ok());
        assert!(jiff::civil::Date::strptime("%Y-%m-%d", end_date).is_ok());
    }

    // Additional edge case tests
    /// SYNTHETIC body (not a recording).
    #[tokio::test]
    async fn test_get_fund_details_unknown_symbol() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/mutual_fund/INVALID_FUND_XYZ"))
            .and(query_param("apikey", "test_key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .expect(1)
            .mount(&server)
            .await;
        let result = mock_client(&server)
            .mutual_funds()
            .get_fund_details("INVALID_FUND_XYZ")
            .await
            .unwrap();
        assert!(result.is_empty());
    }

    /// SYNTHETIC body (not a recording).
    #[tokio::test]
    async fn test_get_fund_historical_without_dates() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/mutual_fund_historical/VTSAX"))
            .and(query_param("apikey", "test_key"))
            .and(query_param_is_missing("from"))
            .and(query_param_is_missing("to"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .expect(1)
            .mount(&server)
            .await;
        let result = mock_client(&server)
            .mutual_funds()
            .get_fund_historical("VTSAX", None, None)
            .await
            .unwrap();
        assert!(result.is_empty());
    }

    /// SYNTHETIC body (not a recording).
    #[tokio::test]
    async fn test_get_fund_holdings_empty_result() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/mutual_fund_holdings/INVALID_FUND"))
            .and(query_param("apikey", "test_key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .expect(1)
            .mount(&server)
            .await;
        let result = mock_client(&server)
            .mutual_funds()
            .get_fund_holdings("INVALID_FUND")
            .await
            .unwrap();
        assert!(result.is_empty());
    }
}
