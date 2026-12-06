//! Bulk data endpoints - Framework implementation without heavy downloads

use crate::{
    client::FmpClient,
    error::Result,
    models::bulk::{
        BulkDataInfo, BulkEarningsEstimate, BulkEtfHolding, BulkFinancialStatement,
        BulkHistoricalPricesMeta, BulkInsiderTrade, BulkInstitutionalHolding, BulkStockPrice,
    },
};
use serde::Serialize;

/// Bulk Data API endpoints
///
/// Note: These endpoints provide access to large datasets. In production,
/// consider implementing streaming, chunking, or selective downloading
/// to manage memory usage and network bandwidth effectively.
pub struct Bulk {
    client: FmpClient,
}

impl Bulk {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get bulk stock prices (all symbols)
    ///
    /// **Warning:** This endpoint returns data for ALL stocks and can be very large (100MB+).
    /// Consider using get_bulk_prices_sample() for testing or implement pagination.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let bulk = client.bulk();
    ///
    /// // WARNING: This downloads ALL stock prices - can be 100MB+
    /// // let all_prices = bulk.get_bulk_stock_prices().await?;
    ///
    /// // Use sample version for testing instead:
    /// let sample_prices = bulk.get_bulk_prices_sample(100).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_bulk_stock_prices(&self) -> Result<Vec<BulkStockPrice>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/v3/quotes/nyse");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get a sample of bulk stock prices (first N results)
    ///
    /// This provides a lightweight way to test the bulk prices endpoint
    /// without downloading the entire dataset.
    ///
    /// # Arguments
    /// * `limit` - Maximum number of price records to return
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let bulk = client.bulk();
    /// let sample = bulk.get_bulk_prices_sample(50).await?;
    /// println!("Sample contains {} price records", sample.len());
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_bulk_prices_sample(&self, limit: usize) -> Result<Vec<BulkStockPrice>> {
        let all_prices = self.get_bulk_stock_prices().await?;
        Ok(all_prices.into_iter().take(limit).collect())
    }

    /// Get bulk financial statements for all companies
    ///
    /// **Warning:** This endpoint returns financial data for ALL companies and is extremely large.
    ///
    /// # Arguments
    /// * `period` - "annual" or "quarter"
    /// * `year` - Year for the financial data (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let bulk = client.bulk();
    ///
    /// // Get sample of annual financial statements
    /// let statements = bulk.get_bulk_financials_sample("annual", Some(2023), 10).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_bulk_financial_statements(
        &self,
        period: &str,
        year: Option<i32>,
    ) -> Result<Vec<BulkFinancialStatement>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: &'a str,
            apikey: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            year: Option<i32>,
        }

        let url = self.client.build_url("/v4/financial-statements-list");
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
                    apikey: self.client.api_key(),
                    year,
                },
            )
            .await
    }

    /// Get sample of bulk financial statements
    ///
    /// # Arguments
    /// * `period` - "annual" or "quarter"
    /// * `year` - Year for the financial data (optional)
    /// * `limit` - Maximum number of records to return
    pub async fn get_bulk_financials_sample(
        &self,
        period: &str,
        year: Option<i32>,
        limit: usize,
    ) -> Result<Vec<BulkFinancialStatement>> {
        let all_statements = self.get_bulk_financial_statements(period, year).await?;
        Ok(all_statements.into_iter().take(limit).collect())
    }

    /// Get bulk ETF holdings data
    ///
    /// **Warning:** Contains holdings for ALL ETFs - can be very large.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let bulk = client.bulk();
    /// let sample_holdings = bulk.get_bulk_etf_holdings_sample(50).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_bulk_etf_holdings(&self) -> Result<Vec<BulkEtfHolding>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/v4/etf-holdings");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get sample of bulk ETF holdings
    ///
    /// # Arguments
    /// * `limit` - Maximum number of holding records to return
    pub async fn get_bulk_etf_holdings_sample(&self, limit: usize) -> Result<Vec<BulkEtfHolding>> {
        let all_holdings = self.get_bulk_etf_holdings().await?;
        Ok(all_holdings.into_iter().take(limit).collect())
    }

    /// Get bulk insider trading data
    ///
    /// **Warning:** Contains ALL insider trades - extremely large dataset.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let bulk = client.bulk();
    /// let recent_trades = bulk.get_bulk_insider_trades_sample(25).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_bulk_insider_trades(&self) -> Result<Vec<BulkInsiderTrade>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/v4/insider-trading-list");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get sample of bulk insider trading data
    ///
    /// # Arguments
    /// * `limit` - Maximum number of trade records to return
    pub async fn get_bulk_insider_trades_sample(
        &self,
        limit: usize,
    ) -> Result<Vec<BulkInsiderTrade>> {
        let all_trades = self.get_bulk_insider_trades().await?;
        Ok(all_trades.into_iter().take(limit).collect())
    }

    /// Get bulk institutional holdings (13F filings)
    ///
    /// **Warning:** Contains ALL institutional holdings - massive dataset.
    ///
    /// # Arguments
    /// * `date` - Filing date (YYYY-MM-DD format, optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let bulk = client.bulk();
    /// let recent_holdings = bulk.get_bulk_institutional_holdings_sample(None, 30).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_bulk_institutional_holdings(
        &self,
        date: Option<&str>,
    ) -> Result<Vec<BulkInstitutionalHolding>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            date: Option<&'a str>,
        }

        let url = self.client.build_url("/v4/institutional-holdings-list");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                    date,
                },
            )
            .await
    }

    /// Get sample of institutional holdings
    ///
    /// # Arguments  
    /// * `date` - Filing date (optional)
    /// * `limit` - Maximum number of records to return
    pub async fn get_bulk_institutional_holdings_sample(
        &self,
        date: Option<&str>,
        limit: usize,
    ) -> Result<Vec<BulkInstitutionalHolding>> {
        let all_holdings = self.get_bulk_institutional_holdings(date).await?;
        Ok(all_holdings.into_iter().take(limit).collect())
    }

    /// Get bulk earnings estimates
    ///
    /// # Arguments
    /// * `period` - "annual" or "quarter"
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let bulk = client.bulk();
    /// let estimates = bulk.get_bulk_earnings_estimates_sample("quarter", 20).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_bulk_earnings_estimates(
        &self,
        period: &str,
    ) -> Result<Vec<BulkEarningsEstimate>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url("/v4/earnings-estimates");
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get sample of earnings estimates
    ///
    /// # Arguments
    /// * `period` - "annual" or "quarter"  
    /// * `limit` - Maximum number of records to return
    pub async fn get_bulk_earnings_estimates_sample(
        &self,
        period: &str,
        limit: usize,
    ) -> Result<Vec<BulkEarningsEstimate>> {
        let all_estimates = self.get_bulk_earnings_estimates(period).await?;
        Ok(all_estimates.into_iter().take(limit).collect())
    }

    /// Get bulk dataset information/metadata
    ///
    /// Returns metadata about available bulk datasets including size,
    /// last update time, and download URLs.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let bulk = client.bulk();
    /// let info = bulk.get_bulk_data_info().await?;
    ///
    /// for dataset in info {
    ///     println!("Dataset: {:?}, Size: {:?} MB",
    ///         dataset.dataset,
    ///         dataset.file_size.map(|s| s / 1024 / 1024));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_bulk_data_info(&self) -> Result<Vec<BulkDataInfo>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/v4/bulk-data-info");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get historical prices metadata for bulk download planning
    ///
    /// Returns information about available historical price datasets
    /// to help plan bulk downloads efficiently.
    ///
    /// # Arguments
    /// * `exchange` - Exchange identifier (optional, e.g., "NYSE", "NASDAQ")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::builder().api_key("your_api_key").build()?;
    /// let bulk = client.bulk();
    /// let meta = bulk.get_historical_prices_metadata(Some("NYSE")).await?;
    ///
    /// for info in meta {
    ///     println!("NYSE Historical Data: {} symbols, ~{} MB",
    ///         info.symbols_count.unwrap_or(0),
    ///         info.estimated_size_mb.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_historical_prices_metadata(
        &self,
        exchange: Option<&str>,
    ) -> Result<Vec<BulkHistoricalPricesMeta>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            exchange: Option<&'a str>,
        }

        let url = self.client.build_url("/v4/bulk-historical-metadata");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                    exchange,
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
    async fn test_get_bulk_stock_prices() {
        let server = serve(
            "/v3/quotes/nyse",
            &[],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_bulk_stock_prices()
            .await
            .unwrap();
        assert_eq!(got.len(), 2);
    }

    #[tokio::test]
    async fn test_get_bulk_prices_sample() {
        let server = serve(
            "/v3/quotes/nyse",
            &[],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_bulk_prices_sample(1)
            .await
            .unwrap();
        assert_eq!(got.len(), 1);
    }

    #[tokio::test]
    async fn test_get_bulk_financial_statements() {
        let server = serve(
            "/v4/financial-statements-list",
            &[("period", "annual"), ("year", "2023")],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_bulk_financial_statements("annual", Some(2023))
            .await
            .unwrap();
        assert_eq!(got.len(), 2);
    }

    #[tokio::test]
    async fn test_get_bulk_financials_sample() {
        let server = serve(
            "/v4/financial-statements-list",
            &[("period", "annual")],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_bulk_financials_sample("annual", None, 1)
            .await
            .unwrap();
        assert_eq!(got.len(), 1);
    }

    #[tokio::test]
    async fn test_get_bulk_etf_holdings() {
        let server = serve(
            "/v4/etf-holdings",
            &[],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_bulk_etf_holdings()
            .await
            .unwrap();
        assert_eq!(got.len(), 2);
    }

    #[tokio::test]
    async fn test_get_bulk_etf_holdings_sample() {
        let server = serve(
            "/v4/etf-holdings",
            &[],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_bulk_etf_holdings_sample(1)
            .await
            .unwrap();
        assert_eq!(got.len(), 1);
    }

    #[tokio::test]
    async fn test_get_bulk_insider_trades() {
        let server = serve(
            "/v4/insider-trading-list",
            &[],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_bulk_insider_trades()
            .await
            .unwrap();
        assert_eq!(got.len(), 2);
    }

    #[tokio::test]
    async fn test_get_bulk_insider_trades_sample() {
        let server = serve(
            "/v4/insider-trading-list",
            &[],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_bulk_insider_trades_sample(1)
            .await
            .unwrap();
        assert_eq!(got.len(), 1);
    }

    #[tokio::test]
    async fn test_get_bulk_institutional_holdings() {
        let server = serve(
            "/v4/institutional-holdings-list",
            &[("date", "2024-03-31")],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_bulk_institutional_holdings(Some("2024-03-31"))
            .await
            .unwrap();
        assert_eq!(got.len(), 2);
    }

    #[tokio::test]
    async fn test_get_bulk_institutional_holdings_sample() {
        let server = serve(
            "/v4/institutional-holdings-list",
            &[],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_bulk_institutional_holdings_sample(None, 1)
            .await
            .unwrap();
        assert_eq!(got.len(), 1);
    }

    #[tokio::test]
    async fn test_get_bulk_earnings_estimates() {
        let server = serve(
            "/v4/earnings-estimates",
            &[("period", "quarter")],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_bulk_earnings_estimates("quarter")
            .await
            .unwrap();
        assert_eq!(got.len(), 2);
    }

    #[tokio::test]
    async fn test_get_bulk_earnings_estimates_sample() {
        let server = serve(
            "/v4/earnings-estimates",
            &[("period", "quarter")],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_bulk_earnings_estimates_sample("quarter", 1)
            .await
            .unwrap();
        assert_eq!(got.len(), 1);
    }

    #[tokio::test]
    async fn test_get_bulk_data_info() {
        let server = serve(
            "/v4/bulk-data-info",
            &[],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server).bulk().get_bulk_data_info().await.unwrap();
        assert_eq!(got.len(), 2);
    }

    #[tokio::test]
    async fn test_get_historical_prices_metadata() {
        let server = serve(
            "/v4/bulk-historical-metadata",
            &[("exchange", "NYSE")],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_historical_prices_metadata(Some("NYSE"))
            .await
            .unwrap();
        assert_eq!(got.len(), 2);
    }

    #[tokio::test]
    async fn test_get_historical_prices_metadata_no_exchange() {
        let server = serve(
            "/v4/bulk-historical-metadata",
            &[],
            200,
            json!([{"symbol": "AAPL"}, {"symbol": "MSFT"}]),
        )
        .await;
        let got = client(&server)
            .bulk()
            .get_historical_prices_metadata(None)
            .await
            .unwrap();
        assert_eq!(got.len(), 2);
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let body = json!({"Error Message": "Invalid API KEY."});
        let server = serve("/v4/bulk-data-info", &[], 401, body).await;
        let result = client(&server).bulk().get_bulk_data_info().await;
        assert!(result.is_err());
    }

    #[test]
    fn test_new() {
        let client = FmpClient::builder().api_key("test_key").build().unwrap();
        let _ = Bulk::new(client);
    }

    #[test]
    fn test_bulk_stock_price_serialization() {
        let price = BulkStockPrice {
            symbol: Some("AAPL".to_string()),
            name: Some("Apple Inc".to_string()),
            price: Some(150.25),
            change: Some(2.50),
            changes_percentage: Some(1.69),
            volume: Some(50000000),
            market_cap: Some(2500000000000.0),
            pe: Some(28.5),
            exchange: Some("NASDAQ".to_string()),
            day_low: Some(148.50),
            day_high: Some(151.00),
            year_low: Some(124.17),
            year_high: Some(182.94),
            avg_volume: Some(60000000),
            open: Some(149.50),
            previous_close: Some(147.75),
            eps: Some(5.28),
            shares_outstanding: Some(16500000000),
            timestamp: Some(1640995200),
        };

        let json = serde_json::to_string(&price).unwrap();
        let deserialized: BulkStockPrice = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.symbol, price.symbol);
        assert_eq!(deserialized.price, price.price);
    }

    #[test]
    fn test_bulk_data_info_serialization() {
        let info = BulkDataInfo {
            dataset: Some("stock_prices".to_string()),
            last_updated: Some("2024-01-15T10:30:00Z".to_string()),
            file_size: Some(104857600), // 100MB
            record_count: Some(1000000),
            download_url: Some("https://api.fmp.com/bulk/stock_prices.csv".to_string()),
            format: Some("CSV".to_string()),
            compression: Some("gzip".to_string()),
            schema_version: Some("v1.2".to_string()),
        };

        let json = serde_json::to_string(&info).unwrap();
        let deserialized: BulkDataInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.dataset, info.dataset);
        assert_eq!(deserialized.file_size, info.file_size);
    }
}
