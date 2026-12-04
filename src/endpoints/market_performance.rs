//! Market performance and market overview endpoints

use crate::{
    client::FmpClient,
    error::Result,
    models::market_performance::{
        MarketHours, PrePostMarket, SectorHistorical, SectorPerformance, StockMover,
    },
};
use serde::Serialize;

/// Market Performance API endpoints
pub struct MarketPerformance {
    client: FmpClient,
}

impl MarketPerformance {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get current sector performance
    ///
    /// Returns the current day's performance for all market sectors.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let sectors = client.market_performance().get_sector_performance().await?;
    /// for sector in sectors {
    ///     println!("{}: {}", sector.sector, sector.changes_percentage.unwrap_or_default());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_sector_performance(&self) -> Result<Vec<SectorPerformance>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/sector-performance");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get historical sector performance
    ///
    /// Returns historical performance data for all sectors over time.
    ///
    /// # Arguments
    /// * `limit` - Maximum number of records to return (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let history = client.market_performance().get_sectors_historical(Some(30)).await?;
    /// for record in history.iter().take(5) {
    ///     println!("{}: Tech {:.2}%, Healthcare {:.2}%",
    ///         record.date,
    ///         record.technology_changes_percentage.unwrap_or(0.0),
    ///         record.healthcare_changes_percentage.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_sectors_historical(
        &self,
        limit: Option<u32>,
    ) -> Result<Vec<SectorHistorical>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/historical-sectors-performance");
        self.client
            .get_with_query(
                &url,
                &Query {
                    limit,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get market hours for exchanges
    ///
    /// Returns trading hours, holidays, and current market status.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let hours = client.market_performance().get_market_hours().await?;
    /// for market in hours {
    ///     if let Some(name) = &market.stock_exchange_name {
    ///         println!("Exchange: {}", name);
    ///         println!("Is Open: {}", market.is_the_stock_market_open.unwrap_or(false));
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_market_hours(&self) -> Result<Vec<MarketHours>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/market-hours");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get stock market gainers
    ///
    /// Returns the top gaining stocks for the current trading day.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let gainers = client.market_performance().get_gainers().await?;
    /// for stock in gainers.iter().take(10) {
    ///     println!("{} ({}): +{:.2}% at ${:.2}",
    ///         stock.name.as_deref().unwrap_or(""),
    ///         stock.symbol,
    ///         stock.changes_percentage.unwrap_or(0.0),
    ///         stock.price.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_gainers(&self) -> Result<Vec<StockMover>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/stock_market/gainers");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get stock market losers
    ///
    /// Returns the top losing stocks for the current trading day.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let losers = client.market_performance().get_losers().await?;
    /// for stock in losers.iter().take(10) {
    ///     println!("{} ({}): {:.2}% at ${:.2}",
    ///         stock.name.as_deref().unwrap_or(""),
    ///         stock.symbol,
    ///         stock.changes_percentage.unwrap_or(0.0),
    ///         stock.price.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_losers(&self) -> Result<Vec<StockMover>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/stock_market/losers");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get most active stocks
    ///
    /// Returns the most actively traded stocks by volume.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let active = client.market_performance().get_most_active().await?;
    /// for stock in active.iter().take(10) {
    ///     println!("{} ({}): {} shares at ${:.2}",
    ///         stock.name.as_deref().unwrap_or(""),
    ///         stock.symbol,
    ///         stock.volume.unwrap_or(0),
    ///         stock.price.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_most_active(&self) -> Result<Vec<StockMover>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/stock_market/actives");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get pre-market and after-hours trading data
    ///
    /// Returns pre-market and after-hours price information for active stocks.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let extended = client.market_performance().get_pre_post_market().await?;
    /// for stock in extended.iter().take(10) {
    ///     println!("{}: Pre ${:.2} ({:+.2}%), After ${:.2} ({:+.2}%)",
    ///         stock.symbol,
    ///         stock.pre_market_price.unwrap_or(0.0),
    ///         stock.pre_market_change_percentage.unwrap_or(0.0),
    ///         stock.after_hours_price.unwrap_or(0.0),
    ///         stock.after_hours_change_percentage.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_pre_post_market(&self) -> Result<Vec<PrePostMarket>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/pre-post-market");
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
    async fn test_get_sector_performance() {
        let server = serve(
            "/sector-performance",
            &[],
            200,
            json!([{"sector": "Energy"}]),
        )
        .await;
        let got = client(&server)
            .market_performance()
            .get_sector_performance()
            .await
            .unwrap();
        assert_eq!(got[0].sector, "Energy");
    }

    #[tokio::test]
    async fn test_get_sectors_historical() {
        let server = serve(
            "/historical-sectors-performance",
            &[("limit", "2")],
            200,
            json!([{"date": "2024-01-02", "energyChangesPercentage": 1.5}]),
        )
        .await;
        let got = client(&server)
            .market_performance()
            .get_sectors_historical(Some(2))
            .await
            .unwrap();
        assert_eq!(got[0].energy_changes_percentage, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_market_hours() {
        let server = serve(
            "/market-hours",
            &[],
            200,
            json!([{"isTheStockMarketOpen": true}]),
        )
        .await;
        let got = client(&server)
            .market_performance()
            .get_market_hours()
            .await
            .unwrap();
        assert_eq!(got[0].is_the_stock_market_open, Some(true));
    }

    #[tokio::test]
    async fn test_get_gainers() {
        let server = serve(
            "/stock_market/gainers",
            &[],
            200,
            json!([{"symbol": "AAPL", "changesPercentage": 1.5}]),
        )
        .await;
        let got = client(&server)
            .market_performance()
            .get_gainers()
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_losers() {
        let server = serve(
            "/stock_market/losers",
            &[],
            200,
            json!([{"symbol": "AAPL", "changesPercentage": 1.5}]),
        )
        .await;
        let got = client(&server)
            .market_performance()
            .get_losers()
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_most_active() {
        let server = serve(
            "/stock_market/actives",
            &[],
            200,
            json!([{"symbol": "AAPL", "changesPercentage": 1.5}]),
        )
        .await;
        let got = client(&server)
            .market_performance()
            .get_most_active()
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_pre_post_market() {
        let server = serve("/pre-post-market", &[], 200, json!([{"symbol": "AAPL"}])).await;
        let got = client(&server)
            .market_performance()
            .get_pre_post_market()
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let body = json!({"Error Message": "Invalid API KEY."});
        let server = serve("/sector-performance", &[], 401, body).await;
        let result = client(&server)
            .market_performance()
            .get_sector_performance()
            .await;
        assert!(result.is_err());
    }
}
