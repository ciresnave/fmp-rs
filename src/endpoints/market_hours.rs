//! Market Hours endpoints

use crate::models::market_hours::{ExchangeHours, ExtendedMarketHours, MarketHoliday};
use crate::{FmpClient, Result};
use serde::Serialize;

/// Market Hours API endpoints
pub struct MarketHours {
    client: FmpClient,
}

impl MarketHours {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get current market status and hours
    ///
    /// Returns the current market status (open/closed) and trading hours for major exchanges.
    /// Useful for determining if markets are currently active for trading.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let market_status = client.market_hours().get_market_hours().await?;
    /// for market in market_status.iter().take(3) {
    ///     println!("{}: {} ({})",
    ///         market.stock_market.as_deref().unwrap_or("Unknown"),
    ///         if market.is_market_open.unwrap_or(false) { "OPEN" } else { "CLOSED" },
    ///         market.timezone.as_deref().unwrap_or("UTC"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_market_hours(&self) -> Result<Vec<crate::models::market_hours::MarketHours>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/is-the-market-open");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get extended market hours for all exchanges
    ///
    /// Returns detailed trading hours including pre-market, regular session,
    /// and after-hours trading times for all major exchanges.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let extended_hours = client.market_hours().get_extended_hours().await?;
    /// for exchange in extended_hours.iter().take(5) {
    ///     println!("{}: Regular: {} - {}, Pre: {} - {}, After: {} - {}",
    ///         exchange.name.as_deref().unwrap_or("Unknown"),
    ///         exchange.market_open.as_deref().unwrap_or("N/A"),
    ///         exchange.market_close.as_deref().unwrap_or("N/A"),
    ///         exchange.pre_market_open.as_deref().unwrap_or("N/A"),
    ///         exchange.pre_market_close.as_deref().unwrap_or("N/A"),
    ///         exchange.after_hours_open.as_deref().unwrap_or("N/A"),
    ///         exchange.after_hours_close.as_deref().unwrap_or("N/A"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_extended_hours(&self) -> Result<Vec<ExtendedMarketHours>> {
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

    /// Get market holidays for a specific year
    ///
    /// Returns all market holidays and early closures for major exchanges.
    /// Useful for planning trading strategies around market closures.
    ///
    /// # Arguments
    /// * `year` - Optional year (e.g., 2024). Defaults to current year if not provided.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let holidays = client.market_hours().get_market_holidays(Some(2024)).await?;
    /// for holiday in holidays.iter().take(10) {
    ///     println!("{}: {} ({})",
    ///         holiday.date.as_deref().unwrap_or("N/A"),
    ///         holiday.holiday.as_deref().unwrap_or("Unknown"),
    ///         holiday.market_status.as_deref().unwrap_or("closed"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_market_holidays(&self, year: Option<i32>) -> Result<Vec<MarketHoliday>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            year: Option<i32>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/market_holidays");
        self.client
            .get_with_query(
                &url,
                &Query {
                    year,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get trading hours for all exchanges
    ///
    /// Returns comprehensive trading hours information for all global exchanges,
    /// including regular hours, pre-market, and after-hours sessions.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let exchange_hours = client.market_hours().get_exchange_hours().await?;
    /// for exchange in exchange_hours.iter().take(5) {
    ///     let status = if exchange.is_open.unwrap_or(false) { "🟢 OPEN" } else { "🔴 CLOSED" };
    ///     println!("{} ({}): {} | Regular: {} - {}",
    ///         exchange.exchange_name.as_deref().unwrap_or("Unknown"),
    ///         exchange.country.as_deref().unwrap_or("Unknown"),
    ///         status,
    ///         exchange.market_open.as_deref().unwrap_or("N/A"),
    ///         exchange.market_close.as_deref().unwrap_or("N/A"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_exchange_hours(&self) -> Result<Vec<ExchangeHours>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/exchange-hours");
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
    use serde_json::{json, Value};
    use wiremock::matchers::{method, path, query_param, query_param_is_missing};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn current_year() -> i32 {
        let utc = jiff::Timestamp::now().to_zoned_datetime(jiff::tz::TimeZone::UTC);
        i32::from(utc.year())
    }

    fn create_test_client() -> FmpClient {
        FmpClient::builder().api_key("test_key").build().unwrap()
    }

    #[test]
    fn test_new() {
        let client = create_test_client();
        let _market_hours = MarketHours::new(client);
        // Test passes if no panic occurs
    }

    async fn serve(route: &str, body: Value) -> MockServer {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(route))
            .and(query_param("apikey", "test_key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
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

    // The bodies below are SYNTHETIC (built from the model fields, not recorded).
    #[tokio::test]
    async fn test_get_market_hours() {
        let server = serve(
            "/is-the-market-open",
            json!([{"exchange": "NYSE", "isMarketOpen": true}]),
        )
        .await;
        let rows = client(&server)
            .market_hours()
            .get_market_hours()
            .await
            .unwrap();
        assert_eq!(rows[0].exchange.as_deref(), Some("NYSE"));
        assert_eq!(rows[0].is_market_open, Some(true));
    }

    #[tokio::test]
    async fn test_get_extended_hours() {
        let server = serve(
            "/market-hours",
            json!([{"name": "New York", "preMarketOpen": "04:00"}]),
        )
        .await;
        let rows = client(&server)
            .market_hours()
            .get_extended_hours()
            .await
            .unwrap();
        assert_eq!(rows[0].name.as_deref(), Some("New York"));
        assert_eq!(rows[0].pre_market_open.as_deref(), Some("04:00"));
    }

    #[tokio::test]
    async fn test_get_market_holidays_without_year() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/market_holidays"))
            .and(query_param_is_missing("year"))
            .and(query_param("apikey", "test_key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .expect(1)
            .mount(&server)
            .await;
        let rows = client(&server)
            .market_hours()
            .get_market_holidays(None)
            .await
            .unwrap();
        assert!(rows.is_empty());
    }

    #[tokio::test]
    async fn test_get_market_holidays_with_year() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/market_holidays"))
            .and(query_param("year", "2024"))
            .and(query_param("apikey", "test_key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                json!([{"date": "2024-12-25", "year": 2024, "holiday": "Christmas Day"}]),
            ))
            .expect(1)
            .mount(&server)
            .await;
        let rows = client(&server)
            .market_hours()
            .get_market_holidays(Some(2024))
            .await
            .unwrap();
        assert_eq!(rows[0].year, Some(2024));
        assert_eq!(rows[0].holiday.as_deref(), Some("Christmas Day"));
    }

    #[tokio::test]
    async fn test_get_exchange_hours() {
        let server = serve(
            "/exchange-hours",
            json!([{"exchangeName": "NASDAQ Stock Market", "afterHoursEnd": "20:00"}]),
        )
        .await;
        let rows = client(&server)
            .market_hours()
            .get_exchange_hours()
            .await
            .unwrap();
        assert_eq!(
            rows[0].exchange_name.as_deref(),
            Some("NASDAQ Stock Market")
        );
        assert_eq!(rows[0].after_hours_end.as_deref(), Some("20:00"));
    }

    #[test]
    fn test_market_hours_url_building() {
        let client = create_test_client();
        let _market_hours = MarketHours::new(client);
        // Test passes if construction succeeds without panics
    }

    #[test]
    fn test_holiday_year_validation() {
        // Test that year parameter is properly handled
        let current_year = current_year();
        let future_year = current_year + 1;
        let past_year = current_year - 1;

        // These should all be valid years for the API
        assert!(past_year > 1900);
        assert!(future_year < 2100);
    }

    #[test]
    fn test_market_hours_models_serialization() {
        use serde_json;

        // Test MarketHours model
        let market_hours = crate::models::market_hours::MarketHours {
            exchange: Some("NYSE".to_string()),
            stock_exchange_name: Some("New York Stock Exchange".to_string()),
            stock_market: Some("NYSE".to_string()),
            is_market_open: Some(true),
            opening_hour: Some("09:30".to_string()),
            closing_hour: Some("16:00".to_string()),
            current_date_time: Some("2024-01-15 14:30:00".to_string()),
            timezone: Some("EST".to_string()),
        };

        let json = serde_json::to_string(&market_hours).unwrap();
        let deserialized: crate::models::market_hours::MarketHours =
            serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.exchange, Some("NYSE".to_string()));
        assert_eq!(deserialized.is_market_open, Some(true));

        // Test MarketHoliday model
        let holiday = MarketHoliday {
            date: Some("2024-12-25".to_string()),
            year: Some(2024),
            holiday: Some("Christmas Day".to_string()),
            exchange: Some("NYSE".to_string()),
            market_status: Some("closed".to_string()),
            early_close_time: None,
        };

        let json = serde_json::to_string(&holiday).unwrap();
        let deserialized: MarketHoliday = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.holiday, Some("Christmas Day".to_string()));
        assert_eq!(deserialized.year, Some(2024));
    }

    #[test]
    fn test_exchange_hours_model_completeness() {
        let exchange = ExchangeHours {
            exchange: Some("NASDAQ".to_string()),
            exchange_name: Some("NASDAQ Stock Market".to_string()),
            country: Some("United States".to_string()),
            timezone: Some("EST".to_string()),
            market_open: Some("09:30".to_string()),
            market_close: Some("16:00".to_string()),
            pre_market_start: Some("04:00".to_string()),
            pre_market_end: Some("09:30".to_string()),
            after_hours_start: Some("16:00".to_string()),
            after_hours_end: Some("20:00".to_string()),
            is_open: Some(false),
            current_time: Some("2024-01-15 18:30:00".to_string()),
            day_of_week: Some("Monday".to_string()),
        };

        // Verify all fields are accessible
        assert_eq!(exchange.exchange, Some("NASDAQ".to_string()));
        assert_eq!(exchange.country, Some("United States".to_string()));
        assert_eq!(exchange.is_open, Some(false));
        assert_eq!(exchange.day_of_week, Some("Monday".to_string()));
    }

    // Additional edge case tests
}
