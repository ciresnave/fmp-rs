//! SEC filings endpoints

use crate::{
    client::FmpClient,
    error::Result,
    models::sec_filings::{
        CikSearch, CompanyName, Form13F, Form4, InsiderOwnership, SecFiling, SecFilingRss,
    },
};
use serde::Serialize;

/// SEC Filings API endpoints
pub struct SecFilings {
    client: FmpClient,
}

impl SecFilings {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get SEC filings for a symbol
    ///
    /// Returns SEC filings (10-K, 10-Q, 8-K, etc.) for a given stock symbol.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    /// * `limit` - Maximum number of filings to return (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let filings = client.sec_filings().get_sec_filings("AAPL", Some(10)).await?;
    /// for filing in filings {
    ///     println!("{}: {} on {}",
    ///         filing.symbol,
    ///         filing.filing_type.unwrap_or_default(),
    ///         filing.filing_date.unwrap_or_default());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_sec_filings(
        &self,
        symbol: &str,
        limit: Option<u32>,
    ) -> Result<Vec<SecFiling>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self.client.build_url(&format!("/sec_filings/{}", symbol));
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

    /// Get SEC filings RSS feed
    ///
    /// Returns recent SEC filings from the RSS feed with optional filtering.
    ///
    /// # Arguments
    /// * `limit` - Maximum number of filings to return (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let rss = client.sec_filings().get_sec_rss_feed(Some(20)).await?;
    /// for item in rss.iter().take(10) {
    ///     println!("{}: {} - {}",
    ///         item.symbol.as_deref().unwrap_or("N/A"),
    ///         item.form_type.as_deref().unwrap_or("N/A"),
    ///         item.title.as_deref().unwrap_or("N/A"));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_sec_rss_feed(&self, limit: Option<u32>) -> Result<Vec<SecFilingRss>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/rss_feed");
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

    /// Get Form 13F filings
    ///
    /// Returns institutional holdings from Form 13F filings.
    ///
    /// # Arguments
    /// * `cik` - CIK number of the institution
    /// * `date` - Filing date (optional, format: YYYY-MM-DD)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let holdings = client.sec_filings().get_form_13f("0001067983", None).await?;
    /// for holding in holdings.iter().take(10) {
    ///     println!("{}: {} shares valued at ${}",
    ///         holding.name_of_issuer.as_deref().unwrap_or("N/A"),
    ///         holding.shares.unwrap_or(0),
    ///         holding.market_value.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_form_13f(&self, cik: &str, date: Option<&str>) -> Result<Vec<Form13F>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            date: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self.client.build_url(&format!("/form-thirteen/{}", cik));
        self.client
            .get_with_query(
                &url,
                &Query {
                    date,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get cusip mapper (CUSIP to company info)
    ///
    /// Returns company information for a given CUSIP.
    ///
    /// # Arguments
    /// * `cusip` - CUSIP identifier
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let info = client.sec_filings().get_cusip_mapper("037833100").await?;
    /// for item in info {
    ///     println!("{}: {}", item.cik, item.name.unwrap_or_default());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_cusip_mapper(&self, cusip: &str) -> Result<Vec<CikSearch>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url(&format!("/cusip/{}", cusip));
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Search for CIK by company name
    ///
    /// Returns CIK numbers for companies matching the search query.
    ///
    /// # Arguments
    /// * `name` - Company name to search for
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let results = client.sec_filings().search_cik("Apple").await?;
    /// for result in results {
    ///     println!("CIK {}: {}", result.cik, result.name.unwrap_or_default());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn search_cik(&self, name: &str) -> Result<Vec<CikSearch>> {
        #[derive(Serialize)]
        struct Query<'a> {
            name: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url("/cik-search");
        self.client
            .get_with_query(
                &url,
                &Query {
                    name,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get company name by CIK
    ///
    /// Returns the company name for a given CIK number.
    ///
    /// # Arguments
    /// * `cik` - CIK number
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let company = client.sec_filings().get_company_name_by_cik("0000320193").await?;
    /// for c in company {
    ///     println!("CIK {}: {}", c.cik, c.name);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_company_name_by_cik(&self, cik: &str) -> Result<Vec<CompanyName>> {
        #[derive(Serialize)]
        struct Query<'a> {
            apikey: &'a str,
        }

        let url = self.client.build_url(&format!("/cik/{}", cik));
        self.client
            .get_with_query(
                &url,
                &Query {
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get Form 4 filings (insider ownership changes)
    ///
    /// Returns Form 4 filings showing changes in beneficial ownership by insiders.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    /// * `limit` - Maximum number of filings to return (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let form4 = client.sec_filings().get_form_4("AAPL", Some(20)).await?;
    /// for filing in form4 {
    ///     println!("{}: {} - {} shares at ${}",
    ///         filing.reporting_name.as_deref().unwrap_or("N/A"),
    ///         filing.transaction_type.as_deref().unwrap_or("N/A"),
    ///         filing.securities_transacted.unwrap_or(0.0),
    ///         filing.price.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_form_4(&self, symbol: &str, limit: Option<u32>) -> Result<Vec<Form4>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self.client.build_url(&format!("/form-four/{}", symbol));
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

    /// Get insider ownership summary
    ///
    /// Returns a summary of insider ownership from Forms 3, 4, and 5.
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
    /// let ownership = client.sec_filings().get_insider_ownership("AAPL", Some(10)).await?;
    /// for record in ownership {
    ///     println!("{}: owns {} shares",
    ///         record.reporting_name.as_deref().unwrap_or("N/A"),
    ///         record.securities_owned.unwrap_or(0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_insider_ownership(
        &self,
        symbol: &str,
        limit: Option<u32>,
    ) -> Result<Vec<InsiderOwnership>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/insider-ownership/{}", symbol));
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
    async fn test_get_sec_filings() {
        let server = serve(
            "/sec_filings/AAPL",
            &[("limit", "5")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .sec_filings()
            .get_sec_filings("AAPL", Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_sec_filings_no_limit() {
        let server = serve("/sec_filings/AAPL", &[], 200, json!([{"symbol": "AAPL"}])).await;
        let got = client(&server)
            .sec_filings()
            .get_sec_filings("AAPL", None)
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_sec_rss_feed() {
        let server = serve(
            "/rss_feed",
            &[("limit", "5")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .sec_filings()
            .get_sec_rss_feed(Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].symbol.as_deref(), Some("AAPL"));
    }

    #[tokio::test]
    async fn test_get_form_13f() {
        let server = serve(
            "/form-thirteen/0001067983",
            &[],
            200,
            json!([{"cusip": "037833100"}]),
        )
        .await;
        let got = client(&server)
            .sec_filings()
            .get_form_13f("0001067983", None)
            .await
            .unwrap();
        assert_eq!(got[0].cusip.as_deref(), Some("037833100"));
    }

    #[tokio::test]
    async fn test_get_form_13f_with_date() {
        let server = serve(
            "/form-thirteen/0001067983",
            &[("date", "2024-03-31")],
            200,
            json!([{"cusip": "037833100"}]),
        )
        .await;
        let got = client(&server)
            .sec_filings()
            .get_form_13f("0001067983", Some("2024-03-31"))
            .await
            .unwrap();
        assert_eq!(got[0].cusip.as_deref(), Some("037833100"));
    }

    #[tokio::test]
    async fn test_get_cusip_mapper() {
        let server = serve(
            "/cusip/037833100",
            &[],
            200,
            json!([{"cik": "320193", "name": "Apple Inc."}]),
        )
        .await;
        let got = client(&server)
            .sec_filings()
            .get_cusip_mapper("037833100")
            .await
            .unwrap();
        assert_eq!(got[0].cik, "320193");
    }

    #[tokio::test]
    async fn test_search_cik() {
        let server = serve(
            "/cik-search",
            &[("name", "Apple Inc")],
            200,
            json!([{"cik": "320193", "name": "Apple Inc."}]),
        )
        .await;
        let got = client(&server)
            .sec_filings()
            .search_cik("Apple Inc")
            .await
            .unwrap();
        assert_eq!(got[0].cik, "320193");
    }

    #[tokio::test]
    async fn test_get_company_name_by_cik() {
        let server = serve(
            "/cik/320193",
            &[],
            200,
            json!([{"cik": "320193", "name": "Apple Inc."}]),
        )
        .await;
        let got = client(&server)
            .sec_filings()
            .get_company_name_by_cik("320193")
            .await
            .unwrap();
        assert_eq!(got[0].cik, "320193");
    }

    #[tokio::test]
    async fn test_get_form_4() {
        let server = serve(
            "/form-four/AAPL",
            &[("limit", "5")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .sec_filings()
            .get_form_4("AAPL", Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_insider_ownership() {
        let server = serve(
            "/insider-ownership/AAPL",
            &[("limit", "5")],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .sec_filings()
            .get_insider_ownership("AAPL", Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_insider_ownership_no_limit() {
        let server = serve(
            "/insider-ownership/AAPL",
            &[],
            200,
            json!([{"symbol": "AAPL"}]),
        )
        .await;
        let got = client(&server)
            .sec_filings()
            .get_insider_ownership("AAPL", None)
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let body = json!({"Error Message": "Invalid API KEY."});
        let server = serve("/sec_filings/AAPL", &[], 401, body).await;
        let result = client(&server)
            .sec_filings()
            .get_sec_filings("AAPL", None)
            .await;
        assert!(result.is_err());
    }
}
