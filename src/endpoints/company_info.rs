//! Company information endpoints

use crate::client::FmpClient;
use crate::error::Result;
use crate::models::company::{
    CompanyCoreInfo, CompanyOutlook, CompanyProfile, CompanyRating, Executive, MarketCap,
    ShareFloat, StockPeers,
};
use serde::Serialize;

/// Company information API endpoints
pub struct CompanyInfo {
    client: FmpClient,
}

impl CompanyInfo {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get company profile
    pub async fn get_profile(&self, symbol: &str) -> Result<Vec<CompanyProfile>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url("/profile");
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

    /// Get company executives
    pub async fn get_executives(&self, symbol: &str) -> Result<Vec<Executive>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url("/key-executives");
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

    /// Get company market cap
    pub async fn get_market_cap(&self, symbol: &str) -> Result<Vec<MarketCap>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url("/market-capitalization");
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

    /// Get historical market cap
    pub async fn get_historical_market_cap(
        &self,
        symbol: &str,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<MarketCap>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/historical-market-capitalization");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get share float
    pub async fn get_share_float(&self, symbol: &str) -> Result<Vec<ShareFloat>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url("/shares-float");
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

    /// Get stock peers
    pub async fn get_peers(&self, symbol: &str) -> Result<Vec<StockPeers>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url("/stock-peers");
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

    /// Get comprehensive company outlook
    ///
    /// Returns a comprehensive view of company data including profile, metrics,
    /// ratios, insider trades, executives, and more.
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
    /// let outlook = client.company_info().get_outlook("AAPL").await?;
    /// println!("Company: {}", outlook.profile.company_name);
    /// if let Some(rating) = &outlook.rating {
    ///     if let Some(r) = rating.first() {
    ///         println!("Rating: {} (Score: {})", r.rating, r.rating_score);
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_outlook(&self, symbol: &str) -> Result<CompanyOutlook> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url("/company-outlook");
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

    /// Get company rating
    ///
    /// Returns the company's rating and score based on various financial metrics.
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
    /// let ratings = client.company_info().get_rating("AAPL").await?;
    /// for rating in ratings {
    ///     println!("Rating: {} (Score: {})", rating.rating, rating.rating_score);
    ///     println!("Recommendation: {}", rating.rating_recommendation);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_rating(&self, symbol: &str) -> Result<Vec<CompanyRating>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url(&format!("/rating/{}", symbol));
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

    /// Get historical company rating
    ///
    /// Returns historical ratings for a company over time.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    /// * `limit` - Number of results (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let ratings = client.company_info().get_historical_rating("AAPL", Some(10)).await?;
    /// for rating in ratings {
    ///     println!("{}: {} (Score: {})", rating.date, rating.rating, rating.rating_score);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_historical_rating(
        &self,
        symbol: &str,
        limit: Option<u32>,
    ) -> Result<Vec<CompanyRating>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/historical-rating/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    limit,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get company core information
    ///
    /// Returns basic company information including CIK, symbol, and exchange.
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
    /// let infos = client.company_info().get_core_info("AAPL").await?;
    /// for info in &infos {
    ///     println!("CIK: {}, Exchange: {}", info.cik, info.exchange);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_core_info(&self, symbol: &str) -> Result<Vec<CompanyCoreInfo>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url("/company-core-information");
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

    fn profile() -> Value {
        let mut row = json!({"price": 1.5, "beta": 1.0, "averageVolume": 2, "marketCap": 3,
            "lastDividend": 0.5, "change": 0.1, "defaultImage": false});
        for key in [
            "range",
            "currency",
            "cik",
            "isin",
            "cusip",
            "exchangeFullName",
            "exchange",
            "industry",
            "website",
            "description",
            "ceo",
            "sector",
            "country",
            "fullTimeEmployees",
            "phone",
            "address",
            "city",
            "state",
            "zip",
            "image",
            "ipoDate",
        ] {
            row[key] = json!("x");
        }
        row["symbol"] = json!("AAPL");
        row["companyName"] = json!("Apple Inc.");
        for key in ["isEtf", "isActivelyTrading", "isAdr", "isFund"] {
            row[key] = json!(false);
        }
        row
    }

    fn rating() -> Value {
        let mut row = json!({"symbol": "AAPL", "date": "2024-01-02", "rating": "A"});
        row["ratingScore"] = json!(1);
        row["ratingRecommendation"] = json!("Buy");
        for key in ["Dcf", "Roe", "Roa", "De", "Pe", "Pb"] {
            row[format!("ratingDetails{key}Score")] = json!(1);
            row[format!("ratingDetails{key}Recommendation")] = json!("Buy");
        }
        json!([row])
    }

    #[tokio::test]
    async fn test_get_profile() {
        let server = serve("/profile", &[("symbol", "AAPL")], 200, json!([profile()])).await;
        let got = client(&server)
            .company_info()
            .get_profile("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_outlook() {
        let server = serve(
            "/company-outlook",
            &[("symbol", "AAPL")],
            200,
            json!({"profile": profile()}),
        )
        .await;
        let got = client(&server)
            .company_info()
            .get_outlook("AAPL")
            .await
            .unwrap();
        assert_eq!(got.profile.company_name, "Apple Inc.");
    }

    #[tokio::test]
    async fn test_get_executives() {
        let server = serve(
            "/key-executives",
            &[("symbol", "AAPL")],
            200,
            json!([{"title": "CEO", "name": "A B"}]),
        )
        .await;
        let got = client(&server)
            .company_info()
            .get_executives("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].title, "CEO");
    }

    #[tokio::test]
    async fn test_get_market_cap() {
        let server = serve(
            "/market-capitalization",
            &[("symbol", "AAPL")],
            200,
            json!([{"symbol": "AAPL", "date": "2024-01-02", "marketCap": 3}]),
        )
        .await;
        let got = client(&server)
            .company_info()
            .get_market_cap("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].market_cap, 3);
    }

    #[tokio::test]
    async fn test_get_historical_market_cap_with_date_range() {
        let server = serve(
            "/historical-market-capitalization",
            &[
                ("symbol", "AAPL"),
                ("from", "2024-01-01"),
                ("to", "2024-12-31"),
            ],
            200,
            json!([{"symbol": "AAPL", "date": "2024-01-02", "marketCap": 3}]),
        )
        .await;
        let got = client(&server)
            .company_info()
            .get_historical_market_cap("AAPL", Some("2024-01-01"), Some("2024-12-31"))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_share_float() {
        let server = serve(
            "/shares-float",
            &[("symbol", "AAPL")],
            200,
            json!([{"symbol": "AAPL", "freeFloat": 1.5, "floatShares": 2,
            "outstandingShares": 3, "date": "2024-01-02"}]),
        )
        .await;
        let got = client(&server)
            .company_info()
            .get_share_float("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].float_shares, 2);
    }

    #[tokio::test]
    async fn test_get_peers() {
        let server = serve(
            "/stock-peers",
            &[("symbol", "AAPL")],
            200,
            json!([{"symbol": "AAPL", "peersList": ["MSFT"]}]),
        )
        .await;
        let got = client(&server)
            .company_info()
            .get_peers("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].peers, ["MSFT"]);
    }

    #[tokio::test]
    async fn test_get_rating() {
        let server = serve("/rating/AAPL", &[("symbol", "AAPL")], 200, rating()).await;
        let got = client(&server)
            .company_info()
            .get_rating("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_historical_rating() {
        let server = serve(
            "/historical-rating/AAPL",
            &[("symbol", "AAPL"), ("limit", "5")],
            200,
            rating(),
        )
        .await;
        let got = client(&server)
            .company_info()
            .get_historical_rating("AAPL", Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_core_info() {
        let server = serve(
            "/company-core-information",
            &[("symbol", "AAPL")],
            200,
            json!([{"symbol": "AAPL", "cik": "1", "exchange": "NASDAQ"}]),
        )
        .await;
        let got = client(&server)
            .company_info()
            .get_core_info("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_empty_symbol() {
        let server = serve("/profile", &[("symbol", "")], 200, json!([])).await;
        let got = client(&server)
            .company_info()
            .get_profile("")
            .await
            .unwrap();
        assert!(got.is_empty());
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let body = json!({"Error Message": "Invalid API KEY."});
        let server = serve("/profile", &[], 401, body).await;
        let result = client(&server).company_info().get_profile("AAPL").await;
        assert!(result.is_err());
    }

    #[test]
    fn test_new() {
        let client = FmpClient::builder().api_key("test_key").build().unwrap();
        let _ = CompanyInfo::new(client);
    }
}
