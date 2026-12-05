//! Commodities endpoints

use crate::{
    client::FmpClient,
    error::Result,
    models::commodities::{
        CommodityHistorical, CommodityIntraday, CommodityQuote, CommoditySymbol,
    },
};
use serde::{Deserialize, Serialize};

/// Commodities API endpoints
pub struct Commodities {
    client: FmpClient,
}

impl Commodities {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get list of available commodities
    ///
    /// Returns all available commodity symbols (gold, silver, oil, etc.).
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let commodities = client.commodities().get_commodity_list().await?;
    /// for commodity in commodities.iter().take(10) {
    ///     println!("{}: {}", commodity.symbol, commodity.name.as_deref().unwrap_or("N/A"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_commodity_list(&self) -> Result<Vec<CommoditySymbol>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url("/symbol/available-commodities");
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get real-time commodity quote
    ///
    /// Returns current price and market data for a commodity.
    ///
    /// # Arguments
    /// * `symbol` - Commodity symbol (e.g., "GCUSD" for gold, "CLUSD" for crude oil)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let quote = client.commodities().get_commodity_quote("GCUSD").await?;
    /// if let Some(q) = quote.first() {
    ///     println!("Gold Price: ${:.2}/oz", q.price.unwrap_or(0.0));
    ///     println!("Change: {:+.2}%", q.changes_percentage.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_commodity_quote(&self, symbol: &str) -> Result<Vec<CommodityQuote>> {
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

    /// Get historical commodity prices
    ///
    /// Returns daily historical price data for a commodity.
    ///
    /// # Arguments
    /// * `symbol` - Commodity symbol (e.g., "GCUSD" for gold)
    /// * `from` - Start date (optional, format: YYYY-MM-DD)
    /// * `to` - End date (optional, format: YYYY-MM-DD)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let history = client.commodities().get_commodity_historical("GCUSD", None, None).await?;
    /// for day in history.iter().take(5) {
    ///     println!("{}: ${:.2}/oz", day.date, day.close);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_commodity_historical(
        &self,
        symbol: &str,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<CommodityHistorical>> {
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
            historical: Vec<CommodityHistorical>,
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

    /// Get intraday commodity prices
    ///
    /// Returns intraday price data at various intervals.
    ///
    /// # Arguments
    /// * `symbol` - Commodity symbol (e.g., "GCUSD")
    /// * `interval` - Time interval ("1min", "5min", "15min", "30min", "1hour", "4hour")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let intraday = client.commodities().get_commodity_intraday("GCUSD", "5min").await?;
    /// for tick in intraday.iter().take(10) {
    ///     println!("{}: ${:.2}", tick.date, tick.close);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_commodity_intraday(
        &self,
        symbol: &str,
        interval: &str,
    ) -> Result<Vec<CommodityIntraday>> {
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
    async fn test_get_commodity_list() {
        let server = serve(
            "/symbol/available-commodities",
            200,
            json!([{"symbol": "GCUSD", "name": "Gold"}]),
        )
        .await;
        let list = client(&server)
            .commodities()
            .get_commodity_list()
            .await
            .unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].symbol, "GCUSD");
    }

    #[tokio::test]
    async fn test_get_commodity_quote() {
        for symbol in ["GCUSD", "CLUSD", "SIUSD"] {
            let server = serve(
                &format!("/quote/{symbol}"),
                200,
                json!([{"symbol": symbol, "price": 2005.5, "changesPercentage": 0.5}]),
            )
            .await;
            let quotes = client(&server)
                .commodities()
                .get_commodity_quote(symbol)
                .await
                .unwrap();
            assert_eq!(quotes[0].symbol, symbol);
            assert_eq!(quotes[0].price, Some(2005.5));
            assert_eq!(quotes[0].changes_percentage, Some(0.5));
        }
    }

    #[tokio::test]
    async fn test_get_commodity_historical() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/historical-price-full/GCUSD"))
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
            .commodities()
            .get_commodity_historical("GCUSD", None, None)
            .await
            .unwrap();
        assert_eq!(history[0].date, "2024-01-02");
        assert_eq!(history[0].close, 2005.5);
    }

    #[tokio::test]
    async fn test_commodity_historical_with_dates() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/historical-price-full/GCUSD"))
            .and(query_param("from", "2024-01-01"))
            .and(query_param("to", "2024-01-31"))
            .and(query_param("apikey", "test_key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"historical": []})))
            .expect(1)
            .mount(&server)
            .await;
        let history = client(&server)
            .commodities()
            .get_commodity_historical("GCUSD", Some("2024-01-01"), Some("2024-01-31"))
            .await
            .unwrap();
        assert!(history.is_empty());
    }

    #[tokio::test]
    async fn test_get_commodity_intraday() {
        for interval in ["1min", "5min", "15min", "1hour"] {
            let server = serve(
                &format!("/historical-chart/{interval}/GCUSD"),
                200,
                json!([candle("2024-01-02 10:00:00")]),
            )
            .await;
            let ticks = client(&server)
                .commodities()
                .get_commodity_intraday("GCUSD", interval)
                .await
                .unwrap();
            assert_eq!(ticks[0].close, 2005.5);
        }
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let server = serve(
            "/symbol/available-commodities",
            401,
            json!({"Error Message": "Invalid API KEY."}),
        )
        .await;
        let result = client(&server).commodities().get_commodity_list().await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_invalid_symbol() {
        let server = serve("/quote/INVALIDCOMMODITY123", 200, json!([])).await;
        let quotes = client(&server)
            .commodities()
            .get_commodity_quote("INVALIDCOMMODITY123")
            .await
            .unwrap();
        assert!(quotes.is_empty());
    }
}
