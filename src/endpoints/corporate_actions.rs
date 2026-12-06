//! Corporate actions endpoints (earnings, IPOs, dividends, splits)

use crate::{
    client::FmpClient,
    error::Result,
    models::corporate_actions::{
        DividendCalendar, EarningsCalendar, EarningsConfirmation, EconomicCalendar,
        HistoricalEarnings, IpoCalendar, StockSplitCalendar,
    },
};
use serde::Serialize;

/// Corporate Actions API endpoints
pub struct CorporateActions {
    client: FmpClient,
}

impl CorporateActions {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get earnings calendar
    ///
    /// Returns upcoming earnings announcements with estimates.
    ///
    /// # Arguments
    /// * `from` - Start date (optional, format: YYYY-MM-DD)
    /// * `to` - End date (optional, format: YYYY-MM-DD)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let calendar = client.corporate_actions().get_earnings_calendar(None, None).await?;
    /// for earning in calendar.iter().take(10) {
    ///     println!("{}: {} - EPS Est: {}, Revenue Est: ${}M",
    ///         earning.date.as_deref().unwrap_or("N/A"),
    ///         earning.symbol,
    ///         earning.eps_estimated.unwrap_or(0.0),
    ///         earning.revenue_estimated.unwrap_or(0.0) / 1_000_000.0);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_earnings_calendar(
        &self,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<EarningsCalendar>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/earning_calendar");
        self.client
            .get_with_query(
                &url,
                &Query {
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get historical earnings for a symbol
    ///
    /// Returns past earnings results with actuals vs. estimates.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    /// * `limit` - Maximum number of records to return (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let history = client.corporate_actions().get_historical_earnings("AAPL", Some(8)).await?;
    /// for earning in history {
    ///     println!("{}: EPS {} (est: {})",
    ///         earning.date.unwrap_or_default(),
    ///         earning.eps.unwrap_or(0.0),
    ///         earning.eps_estimated.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_historical_earnings(
        &self,
        symbol: &str,
        limit: Option<u32>,
    ) -> Result<Vec<HistoricalEarnings>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/historical/earning_calendar/{}", symbol));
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

    /// Get IPO calendar
    ///
    /// Returns upcoming and recent IPO listings.
    ///
    /// # Arguments
    /// * `from` - Start date (optional, format: YYYY-MM-DD)
    /// * `to` - End date (optional, format: YYYY-MM-DD)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let ipos = client.corporate_actions().get_ipo_calendar(None, None).await?;
    /// for ipo in ipos.iter().take(10) {
    ///     println!("{}: {} ({}) - {} shares at {}",
    ///         ipo.date.as_deref().unwrap_or("N/A"),
    ///         ipo.company.as_deref().unwrap_or("N/A"),
    ///         ipo.symbol,
    ///         ipo.number_of_shares.unwrap_or(0),
    ///         ipo.price.as_deref().unwrap_or("N/A"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_ipo_calendar(
        &self,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<IpoCalendar>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/ipo_calendar");
        self.client
            .get_with_query(
                &url,
                &Query {
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get stock split calendar
    ///
    /// Returns upcoming and recent stock splits.
    ///
    /// # Arguments
    /// * `from` - Start date (optional, format: YYYY-MM-DD)
    /// * `to` - End date (optional, format: YYYY-MM-DD)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let splits = client.corporate_actions().get_stock_split_calendar(None, None).await?;
    /// for split in splits.iter().take(10) {
    ///     println!("{}: {} - {} split",
    ///         split.date.as_deref().unwrap_or("N/A"),
    ///         split.symbol,
    ///         split.split.as_deref().unwrap_or("N/A"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_stock_split_calendar(
        &self,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<StockSplitCalendar>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/stock_split_calendar");
        self.client
            .get_with_query(
                &url,
                &Query {
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get dividend calendar
    ///
    /// Returns upcoming and recent dividend declarations.
    ///
    /// # Arguments
    /// * `from` - Start date (optional, format: YYYY-MM-DD)
    /// * `to` - End date (optional, format: YYYY-MM-DD)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let dividends = client.corporate_actions().get_dividend_calendar(None, None).await?;
    /// for div in dividends.iter().take(10) {
    ///     println!("{}: {} - ${} per share",
    ///         div.date.as_deref().unwrap_or("N/A"),
    ///         div.symbol,
    ///         div.dividend.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_dividend_calendar(
        &self,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<DividendCalendar>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/stock_dividend_calendar");
        self.client
            .get_with_query(
                &url,
                &Query {
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get economic calendar
    ///
    /// Returns upcoming economic events and indicators.
    ///
    /// # Arguments
    /// * `from` - Start date (optional, format: YYYY-MM-DD)
    /// * `to` - End date (optional, format: YYYY-MM-DD)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let events = client.corporate_actions().get_economic_calendar(None, None).await?;
    /// for event in events.iter().take(10) {
    ///     println!("{}: {} - {} (Impact: {})",
    ///         event.date.as_deref().unwrap_or("N/A"),
    ///         event.country.as_deref().unwrap_or("N/A"),
    ///         event.event.as_deref().unwrap_or("N/A"),
    ///         event.impact.as_deref().unwrap_or("N/A"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_economic_calendar(
        &self,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<EconomicCalendar>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/economic_calendar");
        self.client
            .get_with_query(
                &url,
                &Query {
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get earnings confirmations
    ///
    /// Returns confirmed earnings dates and times.
    ///
    /// # Arguments
    /// * `from` - Start date (optional, format: YYYY-MM-DD)
    /// * `to` - End date (optional, format: YYYY-MM-DD)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let confirmations = client.corporate_actions().get_earnings_confirmations(None, None).await?;
    /// for conf in confirmations.iter().take(10) {
    ///     println!("{}: {} ({})",
    ///         conf.publication_date.as_deref().unwrap_or("N/A"),
    ///         conf.symbol,
    ///         conf.when.as_deref().unwrap_or("N/A"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_earnings_confirmations(
        &self,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<EarningsConfirmation>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/earnings-confirmed");
        self.client
            .get_with_query(
                &url,
                &Query {
                    from,
                    to,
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
    async fn test_get_earnings_calendar() {
        let server = serve(
            "/earning_calendar",
            &[("from", "2024-01-01"), ("to", "2024-01-31")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .corporate_actions()
            .get_earnings_calendar(Some("2024-01-01"), Some("2024-01-31"))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_ipo_calendar() {
        let server = serve(
            "/ipo_calendar",
            &[("from", "2024-01-01"), ("to", "2024-01-31")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .corporate_actions()
            .get_ipo_calendar(Some("2024-01-01"), Some("2024-01-31"))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_stock_split_calendar() {
        let server = serve(
            "/stock_split_calendar",
            &[("from", "2024-01-01"), ("to", "2024-01-31")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .corporate_actions()
            .get_stock_split_calendar(Some("2024-01-01"), Some("2024-01-31"))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_dividend_calendar() {
        let server = serve(
            "/stock_dividend_calendar",
            &[("from", "2024-01-01"), ("to", "2024-01-31")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .corporate_actions()
            .get_dividend_calendar(Some("2024-01-01"), Some("2024-01-31"))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_earnings_confirmations() {
        let server = serve(
            "/earnings-confirmed",
            &[("from", "2024-01-01"), ("to", "2024-01-31")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .corporate_actions()
            .get_earnings_confirmations(Some("2024-01-01"), Some("2024-01-31"))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_economic_calendar() {
        let server = serve(
            "/economic_calendar",
            &[("from", "2024-01-01"), ("to", "2024-01-31")],
            200,
            json!([{"event": "CPI"}]),
        )
        .await;
        let got = client(&server)
            .corporate_actions()
            .get_economic_calendar(Some("2024-01-01"), Some("2024-01-31"))
            .await
            .unwrap();
        assert_eq!(got[0].event.as_deref(), Some("CPI"));
    }

    #[tokio::test]
    async fn test_get_historical_earnings() {
        let server = serve(
            "/historical/earning_calendar/AAPL",
            &[("limit", "4")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .corporate_actions()
            .get_historical_earnings("AAPL", Some(4))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let body = json!({"Error Message": "Invalid API KEY."});
        let server = serve("/ipo_calendar", &[], 401, body).await;
        let result = client(&server)
            .corporate_actions()
            .get_ipo_calendar(None, None)
            .await;
        assert!(result.is_err());
    }
}
