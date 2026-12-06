//! News endpoints

use crate::client::FmpClient;
use crate::models::news::{NewsArticle, PressRelease};
use crate::Result;
use serde::Serialize;

/// News API endpoints
pub struct News {
    client: FmpClient,
}

#[derive(Debug, Clone, Serialize)]
struct NewsQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    page: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u32>,
}

#[derive(Debug, Serialize)]
struct TickerNewsQuery<'a> {
    tickers: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    page: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u32>,
}

impl News {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get general stock news
    ///
    /// # Arguments
    /// * `page` - Page number (optional)
    /// * `limit` - Number of results per page (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let news = client.news().get_stock_news(Some(0), Some(50)).await?;
    /// for article in news {
    ///     println!("{}: {}", article.symbol.unwrap_or_default(), article.title);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_stock_news(
        &self,
        page: Option<u32>,
        limit: Option<u32>,
    ) -> Result<Vec<NewsArticle>> {
        let query = NewsQuery { page, limit };
        self.client.get_keyed("fmp/articles", &query).await
    }

    /// Get news for a specific symbol
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    /// * `page` - Page number (optional)
    /// * `limit` - Number of results per page (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let news = client.news().get_symbol_news("AAPL", Some(0), Some(10)).await?;
    /// for article in news {
    ///     println!("{}: {}", article.published_date, article.title);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_symbol_news(
        &self,
        symbol: &str,
        page: Option<u32>,
        limit: Option<u32>,
    ) -> Result<Vec<NewsArticle>> {
        let query = TickerNewsQuery {
            tickers: symbol,
            page,
            limit,
        };
        self.client.get_keyed("stock_news", &query).await
    }

    /// Get news for multiple symbols
    ///
    /// # Arguments
    /// * `symbols` - List of stock symbols
    /// * `page` - Page number (optional)
    /// * `limit` - Number of results per page (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let symbols = vec!["AAPL", "MSFT", "GOOGL"];
    /// let news = client.news().get_symbols_news(&symbols, Some(0), Some(20)).await?;
    /// for article in news {
    ///     println!("{}: {}", article.symbol.unwrap_or_default(), article.title);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_symbols_news(
        &self,
        symbols: &[&str],
        page: Option<u32>,
        limit: Option<u32>,
    ) -> Result<Vec<NewsArticle>> {
        let tickers = symbols.join(",");
        let query = TickerNewsQuery {
            tickers: &tickers,
            page,
            limit,
        };
        self.client.get_keyed("stock_news", &query).await
    }

    /// Get cryptocurrency news
    ///
    /// # Arguments
    /// * `page` - Page number (optional)
    /// * `limit` - Number of results per page (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let news = client.news().get_crypto_news(Some(0), Some(20)).await?;
    /// for article in news {
    ///     println!("{}: {}", article.symbol.unwrap_or_default(), article.title);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_crypto_news(
        &self,
        page: Option<u32>,
        limit: Option<u32>,
    ) -> Result<Vec<NewsArticle>> {
        let query = NewsQuery { page, limit };
        self.client.get_keyed("crypto_news", &query).await
    }

    /// Get forex news
    ///
    /// # Arguments
    /// * `page` - Page number (optional)
    /// * `limit` - Number of results per page (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let news = client.news().get_forex_news(Some(0), Some(20)).await?;
    /// for article in news {
    ///     println!("{}: {}", article.symbol.unwrap_or_default(), article.title);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_forex_news(
        &self,
        page: Option<u32>,
        limit: Option<u32>,
    ) -> Result<Vec<NewsArticle>> {
        let query = NewsQuery { page, limit };
        self.client.get_keyed("forex_news", &query).await
    }

    /// Get general news (all types)
    ///
    /// # Arguments
    /// * `page` - Page number (optional)
    /// * `limit` - Number of results per page (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let news = client.news().get_general_news(Some(0), Some(50)).await?;
    /// for article in news {
    ///     println!("{}: {}", article.published_date, article.title);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_general_news(
        &self,
        page: Option<u32>,
        limit: Option<u32>,
    ) -> Result<Vec<NewsArticle>> {
        let query = NewsQuery { page, limit };
        self.client.get_keyed("general_news", &query).await
    }

    /// Get press releases for a symbol
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    /// * `page` - Page number (optional)
    /// * `limit` - Number of results per page (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let releases = client.news().get_press_releases("AAPL", Some(0), Some(10)).await?;
    /// for release in releases {
    ///     println!("{}: {}", release.date, release.title);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_press_releases(
        &self,
        symbol: &str,
        page: Option<u32>,
        limit: Option<u32>,
    ) -> Result<Vec<PressRelease>> {
        let query = NewsQuery { page, limit };
        self.client
            .get_keyed(&format!("press-releases/{}", symbol), &query)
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

    fn article() -> Value {
        json!([{"symbol": "AAPL", "publishedDate": "2024-01-02", "title": "T",
            "image": "i", "site": "s", "text": "x", "url": "u"}])
    }

    #[tokio::test]
    async fn test_get_stock_news() {
        let server = serve(
            "/fmp/articles",
            &[("page", "1"), ("limit", "5")],
            200,
            article(),
        )
        .await;
        let got = client(&server)
            .news()
            .get_stock_news(Some(1), Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].title, "T");
    }

    #[tokio::test]
    async fn test_get_crypto_news() {
        let server = serve(
            "/crypto_news",
            &[("page", "1"), ("limit", "5")],
            200,
            article(),
        )
        .await;
        let got = client(&server)
            .news()
            .get_crypto_news(Some(1), Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].title, "T");
    }

    #[tokio::test]
    async fn test_get_forex_news() {
        let server = serve(
            "/forex_news",
            &[("page", "1"), ("limit", "5")],
            200,
            article(),
        )
        .await;
        let got = client(&server)
            .news()
            .get_forex_news(Some(1), Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].title, "T");
    }

    #[tokio::test]
    async fn test_get_general_news() {
        let server = serve(
            "/general_news",
            &[("page", "1"), ("limit", "5")],
            200,
            article(),
        )
        .await;
        let got = client(&server)
            .news()
            .get_general_news(Some(1), Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].title, "T");
    }

    #[tokio::test]
    async fn test_get_symbol_news() {
        let server = serve(
            "/stock_news",
            &[("tickers", "AAPL"), ("page", "1"), ("limit", "5")],
            200,
            article(),
        )
        .await;
        let got = client(&server)
            .news()
            .get_symbol_news("AAPL", Some(1), Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].title, "T");
    }

    #[tokio::test]
    async fn test_get_symbols_news() {
        let server = serve(
            "/stock_news",
            &[("tickers", "AAPL,MSFT"), ("limit", "2")],
            200,
            article(),
        )
        .await;
        let got = client(&server)
            .news()
            .get_symbols_news(&["AAPL", "MSFT"], None, Some(2))
            .await
            .unwrap();
        assert_eq!(got[0].title, "T");
    }

    #[tokio::test]
    async fn test_get_symbols_news_empty_array() {
        let server = serve("/stock_news", &[("tickers", "")], 200, json!([])).await;
        let got = client(&server)
            .news()
            .get_symbols_news(&[], None, None)
            .await
            .unwrap();
        assert!(got.is_empty());
    }

    #[tokio::test]
    async fn test_get_press_releases() {
        let server = serve(
            "/press-releases/AAPL",
            &[("page", "1"), ("limit", "5")],
            200,
            json!([{"symbol": "AAPL", "date": "2024-01-02", "title": "T", "text": "x"}]),
        )
        .await;
        let got = client(&server)
            .news()
            .get_press_releases("AAPL", Some(1), Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].title, "T");
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let body = json!({"Error Message": "Invalid API KEY."});
        let server = serve("/fmp/articles", &[], 401, body).await;
        let result = client(&server).news().get_stock_news(None, None).await;
        assert!(result.is_err());
    }

    #[test]
    fn test_new() {
        let client = FmpClient::builder().api_key("test_key").build().unwrap();
        let news = News::new(client);
        assert!(!std::ptr::addr_of!(news.client).is_null());
    }
}
