//! Analyst endpoints

use crate::client::FmpClient;
use crate::models::analyst::{AnalystEstimates, AnalystGrade, ConsensusSummary, PriceTarget};
use crate::models::common::Period;
use crate::Result;
use serde::Serialize;

/// Analyst API endpoints
pub struct Analyst {
    client: FmpClient,
}

#[derive(Debug, Clone, Serialize)]
struct AnalystQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u32>,
}

impl Analyst {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get analyst estimates for a symbol
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    /// * `period` - Period (annual or quarter, optional)
    /// * `limit` - Number of results (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # use fmp_rs::models::common::Period;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let estimates = client.analyst().get_estimates("AAPL", Some(Period::Annual), Some(10)).await?;
    /// for estimate in estimates {
    ///     println!("{}: Estimated EPS {:.2}", estimate.date, estimate.estimated_eps_avg);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_estimates(
        &self,
        symbol: &str,
        period: Option<Period>,
        limit: Option<u32>,
    ) -> Result<Vec<AnalystEstimates>> {
        let query = AnalystQuery {
            period: period.map(|p| p.to_string()),
            limit,
        };
        self.client
            .get_keyed(&format!("analyst-estimates/{}", symbol), &query)
            .await
    }

    /// Get price targets for a symbol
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
    /// let targets = client.analyst().get_price_targets("AAPL").await?;
    /// for target in targets {
    ///     println!("{} from {}: ${:.2}", target.published_date, target.analyst_company, target.price_target);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_price_targets(&self, symbol: &str) -> Result<Vec<PriceTarget>> {
        self.client
            .get_keyed("price-target", &[("symbol", symbol)])
            .await
    }

    /// Get analyst price target consensus for a symbol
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
    /// let consensus = client.analyst().get_price_target_consensus("AAPL").await?;
    /// println!("Target High: ${:.2}, Target Low: ${:.2}",
    ///     consensus.first().unwrap().target_high,
    ///     consensus.first().unwrap().target_low);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_price_target_consensus(
        &self,
        symbol: &str,
    ) -> Result<Vec<PriceTargetConsensus>> {
        self.client
            .get_keyed("price-target-consensus", &[("symbol", symbol)])
            .await
    }

    /// Get analyst recommendations/upgrades for a symbol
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
    /// let grades = client.analyst().get_grades("AAPL").await?;
    /// for grade in grades {
    ///     println!("{} from {}: {} -> {}",
    ///         grade.published_date,
    ///         grade.grading_company,
    ///         grade.previous_grade.unwrap_or_default(),
    ///         grade.new_grade);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_grades(&self, symbol: &str) -> Result<Vec<AnalystGrade>> {
        self.client
            .get_keyed(&format!("grade/{}", symbol), &())
            .await
    }

    /// Get analyst recommendation consensus for a symbol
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
    /// let consensus = client.analyst().get_recommendation_consensus("AAPL").await?;
    /// for rec in consensus {
    ///     println!("Strong Buy: {}, Buy: {}, Hold: {}, Sell: {}, Strong Sell: {}",
    ///         rec.strong_buy, rec.buy, rec.hold, rec.sell, rec.strong_sell);
    ///     println!("Consensus: {}", rec.consensus);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_recommendation_consensus(
        &self,
        symbol: &str,
    ) -> Result<Vec<ConsensusSummary>> {
        self.client
            .get_keyed(&format!("rating/{}", symbol), &())
            .await
    }
}

/// Price target consensus
#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PriceTargetConsensus {
    pub symbol: String,
    pub target_high: f64,
    pub target_low: f64,
    pub target_consensus: f64,
    pub target_median: f64,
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
        let analyst = Analyst::new(client);
        assert!(!std::ptr::addr_of!(analyst.client).is_null());
    }

    #[tokio::test]
    async fn test_get_estimates() {
        let server = serve("/analyst-estimates/AAPL", &[("limit", "1")], 200, json!([{"symbol": "AAPL", "date": "2024-09-30", "estimatedRevenueLow": 7, "estimatedRevenueHigh": 7, "estimatedRevenueAvg": 7, "estimatedEbitdaLow": 7, "estimatedEbitdaHigh": 7, "estimatedEbitdaAvg": 7, "estimatedEbitLow": 7, "estimatedEbitHigh": 7, "estimatedEbitAvg": 7, "estimatedNetIncomeLow": 7, "estimatedNetIncomeHigh": 7, "estimatedNetIncomeAvg": 7, "estimatedSgaExpenseLow": 7, "estimatedSgaExpenseHigh": 7, "estimatedSgaExpenseAvg": 7,
            "estimatedEpsAvg": 1.5, "estimatedEpsHigh": 2.0, "estimatedEpsLow": 1.0,
            "numberAnalystEstimatedRevenue": 3, "numberAnalystsEstimatedEps": 4}])).await;
        let got = client(&server)
            .analyst()
            .get_estimates("AAPL", None, Some(1))
            .await
            .unwrap();
        assert_eq!(got[0].estimated_eps_avg, 1.5);
    }

    #[tokio::test]
    async fn test_get_price_targets() {
        let server = serve("/price-target", &[("symbol", "AAPL")], 200, json!([{"symbol": "AAPL", "publishedDate": "2024-01-02", "newsUrl": "u", "newsTitle": "t",
            "analystName": "n", "priceTarget": 200.0, "adjPriceTarget": 200.0, "priceWhenPosted": 180.0,
            "newsPublisher": "p", "newsBaseUrl": "b", "analystCompany": "c"}])).await;
        let got = client(&server)
            .analyst()
            .get_price_targets("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].price_target, 200.0);
    }

    #[tokio::test]
    async fn test_get_price_target_consensus() {
        let server = serve(
            "/price-target-consensus",
            &[("symbol", "AAPL")],
            200,
            json!([{"symbol": "AAPL", "targetHigh": 3.0, "targetLow": 1.0,
            "targetConsensus": 2.0, "targetMedian": 2.5}]),
        )
        .await;
        let got = client(&server)
            .analyst()
            .get_price_target_consensus("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].target_median, 2.5);
    }

    #[tokio::test]
    async fn test_get_grades() {
        let server = serve(
            "/grade/AAPL",
            &[],
            200,
            json!([{"symbol": "AAPL", "publishedDate": "2024-01-02", "gradingCompany": "c",
            "newGrade": "Buy", "gradeAction": "upgrade"}]),
        )
        .await;
        let got = client(&server).analyst().get_grades("AAPL").await.unwrap();
        assert_eq!(got[0].new_grade, "Buy");
    }

    #[tokio::test]
    async fn test_get_recommendation_consensus() {
        let server = serve(
            "/rating/AAPL",
            &[],
            200,
            json!([{"symbol": "AAPL", "strongBuy": 1, "buy": 2, "hold": 3,
            "sell": 4, "strongSell": 5, "consensus": "Hold"}]),
        )
        .await;
        let got = client(&server)
            .analyst()
            .get_recommendation_consensus("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].strong_sell, 5);
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let body = json!({"Error Message": "Invalid API KEY."});
        let server = serve("/grade/AAPL", &[], 401, body).await;
        let result = client(&server).analyst().get_grades("AAPL").await;
        assert!(result.is_err());
    }
}
