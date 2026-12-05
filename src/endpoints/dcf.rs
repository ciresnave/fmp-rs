//! DCF (Discounted Cash Flow) and valuation endpoints

use crate::{
    client::FmpClient,
    error::Result,
    models::valuation::{AdvancedDcf, Dcf as DcfModel, EnterpriseValue, HistoricalDcf, LeveredDcf},
};
use serde::Serialize;

/// DCF and Valuation API endpoints
pub struct Dcf {
    client: FmpClient,
}

impl Dcf {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get current DCF valuation for a symbol
    ///
    /// Returns the discounted cash flow (DCF) valuation which estimates
    /// the intrinsic value of a stock based on its future cash flows.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let dcf = client.dcf().get_dcf("AAPL").await?;
    /// for valuation in dcf {
    ///     println!("Symbol: {}, DCF: ${:.2}, Stock Price: ${:.2}",
    ///         valuation.symbol,
    ///         valuation.dcf.unwrap_or(0.0),
    ///         valuation.stock_price.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_dcf(&self, symbol: &str) -> Result<Vec<DcfModel>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/discounted-cash-flow/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get historical DCF valuations for a symbol
    ///
    /// Returns DCF valuations over time, allowing comparison of
    /// historical intrinsic values vs. actual stock prices.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let history = client.dcf().get_historical_dcf("AAPL").await?;
    /// for record in history.iter().take(5) {
    ///     println!("{}: DCF ${:.2} vs Stock ${:.2}",
    ///         record.date,
    ///         record.dcf.unwrap_or(0.0),
    ///         record.stock_price.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_historical_dcf(&self, symbol: &str) -> Result<Vec<HistoricalDcf>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url(&format!(
            "/historical-discounted-cash-flow-statement/{}",
            symbol
        ));
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get advanced DCF with detailed assumptions
    ///
    /// Returns DCF valuation with detailed modeling assumptions including
    /// revenue growth, margins, tax rates, WACC, and projected cash flows.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let dcf = client.dcf().get_advanced_dcf("AAPL").await?;
    /// for valuation in dcf {
    ///     println!("DCF: ${:.2}", valuation.dcf.unwrap_or(0.0));
    ///     println!("Revenue Growth: {:.2}%", valuation.revenue_growth.unwrap_or(0.0) * 100.0);
    ///     println!("WACC: {:.2}%", valuation.wacc.unwrap_or(0.0) * 100.0);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_advanced_dcf(&self, symbol: &str) -> Result<Vec<AdvancedDcf>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/advanced_discounted_cash_flow/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get levered DCF (equity value after debt)
    ///
    /// Returns DCF valuation accounting for debt, providing equity value
    /// rather than enterprise value.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let dcf = client.dcf().get_levered_dcf("AAPL").await?;
    /// for valuation in dcf {
    ///     println!("Levered DCF: ${:.2}", valuation.levered_dcf.unwrap_or(0.0));
    ///     println!("Enterprise Value: ${:.2}B", valuation.enterprise_value.unwrap_or(0.0) / 1_000_000_000.0);
    ///     println!("Total Debt: ${:.2}B", valuation.total_debt.unwrap_or(0.0) / 1_000_000_000.0);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_levered_dcf(&self, symbol: &str) -> Result<Vec<LeveredDcf>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/levered_discounted_cash_flow/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get company enterprise value
    ///
    /// Returns the enterprise value calculation, which represents the total
    /// value of a company (market cap + debt - cash).
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let ev = client.dcf().get_enterprise_value("AAPL").await?;
    /// for value in ev {
    ///     println!("Market Cap: ${:.2}B", value.market_capitalization.unwrap_or(0.0) / 1_000_000_000.0);
    ///     println!("+ Debt: ${:.2}B", value.add_total_debt.unwrap_or(0.0) / 1_000_000_000.0);
    ///     println!("- Cash: ${:.2}B", value.minus_cash_and_cash_equivalents.unwrap_or(0.0) / 1_000_000_000.0);
    ///     println!("= Enterprise Value: ${:.2}B", value.enterprise_value.unwrap_or(0.0) / 1_000_000_000.0);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_enterprise_value(&self, symbol: &str) -> Result<Vec<EnterpriseValue>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/enterprise-values/{}", symbol));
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

    #[tokio::test]
    async fn test_get_dcf() {
        let server = serve(
            "/discounted-cash-flow/AAPL",
            200,
            json!([{"symbol": "AAPL", "date": "2024-01-02", "dcf": 150.0, "stockPrice": 140.0}]),
        )
        .await;
        let rows = client(&server).dcf().get_dcf("AAPL").await.unwrap();
        assert_eq!(rows[0].dcf, Some(150.0));
        assert_eq!(rows[0].stock_price, Some(140.0));
    }

    #[tokio::test]
    async fn test_get_historical_dcf() {
        let server = serve(
            "/historical-discounted-cash-flow-statement/AAPL",
            200,
            json!([{"symbol": "AAPL", "date": "2024-01-02", "dcf": 150.0}, {"symbol": "AAPL", "date": "2023-01-02", "dcf": 120.0}]),
        )
        .await;
        let rows = client(&server)
            .dcf()
            .get_historical_dcf("AAPL")
            .await
            .unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].dcf, Some(120.0));
    }

    #[tokio::test]
    async fn test_get_advanced_dcf() {
        let server = serve(
            "/advanced_discounted_cash_flow/AAPL",
            200,
            json!([{"symbol": "AAPL", "date": "2024-01-02", "wacc": 0.09, "revenueGrowth": 0.05}]),
        )
        .await;
        let rows = client(&server)
            .dcf()
            .get_advanced_dcf("AAPL")
            .await
            .unwrap();
        assert_eq!(rows[0].wacc, Some(0.09));
        assert_eq!(rows[0].revenue_growth, Some(0.05));
        assert!(rows[0].free_cash_flows.is_empty());
    }

    #[tokio::test]
    async fn test_get_levered_dcf() {
        let server = serve(
            "/levered_discounted_cash_flow/AAPL",
            200,
            json!([{"symbol": "AAPL", "date": "2024-01-02", "leveredDcf": 130.0, "enterpriseValue": 1000.0}]),
        )
        .await;
        let rows = client(&server).dcf().get_levered_dcf("AAPL").await.unwrap();
        assert_eq!(rows[0].levered_dcf, Some(130.0));
        assert_eq!(rows[0].enterprise_value, Some(1000.0));
    }

    #[tokio::test]
    async fn test_get_enterprise_value() {
        let server = serve(
            "/enterprise-values/AAPL",
            200,
            json!([{"symbol": "AAPL", "date": "2024-01-02", "marketCapitalization": 900.0, "addTotalDebt": 200.0,
                    "minusCashAndCashEquivalents": 100.0}]),
        )
        .await;
        let rows = client(&server)
            .dcf()
            .get_enterprise_value("AAPL")
            .await
            .unwrap();
        assert_eq!(rows[0].market_capitalization, Some(900.0));
        assert_eq!(rows[0].add_total_debt, Some(200.0));
        assert_eq!(rows[0].minus_cash_and_cash_equivalents, Some(100.0));
    }

    #[tokio::test]
    async fn test_get_dcf_invalid_symbol() {
        let server = serve("/discounted-cash-flow/INVALID_XYZ123", 200, json!([])).await;
        let rows = client(&server)
            .dcf()
            .get_dcf("INVALID_XYZ123")
            .await
            .unwrap();
        assert!(rows.is_empty());
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let server = serve(
            "/discounted-cash-flow/AAPL",
            401,
            json!({"Error Message": "Invalid API KEY."}),
        )
        .await;
        let result = client(&server).dcf().get_dcf("AAPL").await;
        assert!(result.is_err());
    }
}
