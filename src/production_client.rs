//! Production-grade FMP client with advanced features.

use crate::bulk_processing::{BulkProcessingConfig, ChunkProcessor};
use crate::cache::{CacheConfig, IntelligentCache, SmartCacheStrategy};
use crate::error::{Error, Result};
use crate::production::{Metrics, PoolConfig, ProductionExecutor, RateLimitConfig, RetryConfig};
use redactant::Secret;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::sync::Arc;
use std::time::Duration;
use tracing::{info, warn};

/// Production-grade FMP client configuration
#[derive(Debug)]
pub struct ProductionConfig {
    /// API key for authentication
    pub api_key: Secret<String>,
    /// Base URL for the API
    pub base_url: String,
    /// Request timeout
    pub timeout: Duration,
    /// Rate limiting configuration
    pub rate_limit: RateLimitConfig,
    /// Connection pool configuration  
    pub pool: PoolConfig,
    /// Retry configuration
    pub retry: RetryConfig,
    /// Cache configuration
    pub cache: CacheConfig,
    /// Bulk processing configuration
    pub bulk_processing: BulkProcessingConfig,
    /// Enable production features
    pub enable_caching: bool,
    pub enable_metrics: bool,
    pub enable_tracing: bool,
}

// By hand because `Secret` is deliberately not `Clone`.
impl Clone for ProductionConfig {
    fn clone(&self) -> Self {
        Self {
            api_key: Secret::new(self.api_key.expose().clone()),
            base_url: self.base_url.clone(),
            timeout: self.timeout,
            rate_limit: self.rate_limit.clone(),
            pool: self.pool.clone(),
            retry: self.retry.clone(),
            cache: self.cache.clone(),
            bulk_processing: self.bulk_processing.clone(),
            enable_caching: self.enable_caching,
            enable_metrics: self.enable_metrics,
            enable_tracing: self.enable_tracing,
        }
    }
}

impl Default for ProductionConfig {
    fn default() -> Self {
        Self {
            api_key: Secret::new(std::env::var("FMP_API_KEY").unwrap_or_default()),
            base_url: "https://financialmodelingprep.com/stable".to_string(),
            timeout: Duration::from_secs(30),
            rate_limit: RateLimitConfig::default(),
            pool: PoolConfig::default(),
            retry: RetryConfig::default(),
            cache: CacheConfig::default(),
            bulk_processing: BulkProcessingConfig::default(),
            enable_caching: true,
            enable_metrics: true,
            enable_tracing: true,
        }
    }
}

/// Production FMP client with advanced features
pub struct ProductionFmpClient {
    config: ProductionConfig,
    executor: Arc<ProductionExecutor>,
    cache: Option<Arc<IntelligentCache<String>>>, // Cache raw JSON responses
}

impl ProductionFmpClient {
    /// Create a new production client
    pub async fn new(config: ProductionConfig) -> Result<Self> {
        if config.api_key.expose().is_empty() {
            return Err(Error::MissingApiKey);
        }

        // Initialize tracing if enabled
        if config.enable_tracing {
            Self::init_tracing();
        }

        // Create production executor
        let executor = Arc::new(ProductionExecutor::new(
            config.pool.clone(),
            config.rate_limit.clone(),
            config.retry.clone(),
            config.timeout,
        )?);

        // Create cache if enabled
        let cache = if config.enable_caching {
            Some(Arc::new(IntelligentCache::new(config.cache.clone())))
        } else {
            None
        };

        info!(
            "Production FMP client initialized with caching: {}, metrics: {}",
            config.enable_caching, config.enable_metrics
        );

        Ok(Self {
            config,
            executor,
            cache,
        })
    }

    /// Create a builder for production client
    pub fn builder() -> ProductionClientBuilder {
        ProductionClientBuilder::new()
    }

    /// Execute a cached API request
    pub async fn get_cached<T>(&self, endpoint: &str, query_params: Option<&str>) -> Result<T>
    where
        T: DeserializeOwned,
    {
        // Generate cache key
        let cache_key = SmartCacheStrategy::generate_cache_key(endpoint, query_params);

        // Try cache first if enabled
        if let Some(cache) = &self.cache {
            if let Some(cached_json) = cache.get(&cache_key).await {
                match serde_json::from_str::<T>(&cached_json) {
                    Ok(data) => return Ok(data),
                    Err(e) => {
                        warn!("Failed to deserialize cached data: {}", e);
                        // Continue to fetch fresh data
                    }
                }
            }
        }

        // Build request: parameters and the API key both go in the URL query
        let url = self.build_url(endpoint);
        let mut request_builder = self.executor.client().get(&url);
        if let Some(params) = query_params {
            let pairs: Vec<_> = url::form_urlencoded::parse(params.as_bytes()).collect();
            request_builder = request_builder.query(&pairs);
        }
        request_builder = request_builder.query(&[("apikey", self.config.api_key.expose())]);

        // Execute with production features
        let value: serde_json::Value = self.executor.execute_request(request_builder).await?;
        let json_response = value.to_string();

        // Parse before caching, so a body that does not fit `T` is never cached
        let data = serde_json::from_str::<T>(&json_response)?;

        // Cache the response if appropriate
        if let Some(cache) = &self.cache {
            if SmartCacheStrategy::should_cache_endpoint(endpoint) {
                let ttl = SmartCacheStrategy::get_ttl_for_endpoint(endpoint);
                cache.set(cache_key, json_response, Some(ttl)).await;
            }
        }

        Ok(data)
    }

    /// Execute API request with query parameters
    pub async fn get_with_query<T, Q>(&self, endpoint: &str, query: &Q) -> Result<T>
    where
        T: DeserializeOwned,
        Q: Serialize,
    {
        // Encode the added parameters the way they will be sent. A query already
        // in `endpoint` is left out here: `get_cached` sends it with the URL.
        let path = endpoint.split('?').next().unwrap_or(endpoint);
        let request = self
            .executor
            .client()
            .get(self.build_url(path))
            .query(query)
            .build()?;
        let query_string = request.url().query().unwrap_or("").to_string();

        self.get_cached(endpoint, Some(&query_string)).await
    }

    /// Process bulk data with memory optimization
    pub async fn process_bulk_data<T, F, R>(&self, data: Vec<T>, processor: F) -> Result<Vec<R>>
    where
        T: Clone + Send + Sync,
        F: Fn(Vec<T>) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<R>> + Send>>
            + Send
            + Sync,
        R: Send,
    {
        let mut chunk_processor = ChunkProcessor::new(self.config.bulk_processing.clone());
        chunk_processor.add_items(data)?;

        chunk_processor.process_chunks(processor).await
    }

    /// Get performance metrics
    pub async fn get_metrics(&self) -> Option<Metrics> {
        if self.config.enable_metrics {
            Some(self.executor.get_metrics().await)
        } else {
            None
        }
    }

    /// Get cache metrics
    pub async fn get_cache_metrics(&self) -> Option<crate::cache::CacheMetrics> {
        if let Some(cache) = &self.cache {
            Some(cache.get_metrics().await)
        } else {
            None
        }
    }

    /// Cleanup expired cache entries
    pub async fn cleanup_cache(&self) {
        if let Some(cache) = &self.cache {
            cache.cleanup_expired().await;
        }
    }

    /// Build full URL from endpoint path
    fn build_url(&self, path: &str) -> String {
        format!("{}/{}", self.config.base_url, path.trim_start_matches('/'))
    }

    /// Initialize tracing
    fn init_tracing() {
        // Only initialize once
        static INIT: std::sync::Once = std::sync::Once::new();
        INIT.call_once(|| {
            tracing_subscriber::fmt().init();
        });
    }

    /// Get health status
    pub async fn health_check(&self) -> Result<bool> {
        // Not through the cache: a cached answer says nothing about the API now
        let request = self
            .executor
            .client()
            .get(self.build_url("search"))
            .query(&[("query", "AAPL"), ("limit", "1")])
            .query(&[("apikey", self.config.api_key.expose())]);
        match self
            .executor
            .execute_request::<serde_json::Value>(request)
            .await
        {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    /// Get a quote for a single symbol
    pub async fn get_quote(&self, symbol: &str) -> Result<Vec<crate::models::quote::StockQuote>> {
        self.get_with_query("quote", &[("symbol", symbol)]).await
    }

    /// Get quotes for multiple symbols using bulk processing
    pub async fn get_quotes_bulk(
        &self,
        symbols: &[&str],
    ) -> Result<Vec<crate::models::quote::StockQuote>> {
        let mut chunks = ChunkProcessor::new(self.config.bulk_processing.clone());
        chunks.add_items(symbols.iter().map(|s| s.to_string()).collect())?;

        // One `batch-quote` request per chunk
        let batches = chunks
            .process_chunks(|chunk: Vec<String>| async move {
                let symbols = chunk.join(",");
                self.get_with_query::<Vec<crate::models::quote::StockQuote>, _>(
                    "batch-quote",
                    &[("symbols", symbols.as_str())],
                )
                .await
            })
            .await?;

        Ok(batches.into_iter().flatten().collect())
    }

    /// Check API health (alias for health_check)
    pub async fn check_health(&self) -> Result<bool> {
        self.health_check().await
    }

    /// Get performance metrics (alias for get_metrics)
    pub async fn get_performance_metrics(&self) -> Option<Metrics> {
        self.get_metrics().await
    }

    // Endpoint accessors (same as regular client but with production features)

    /// Access quote endpoints with production features
    pub fn quote(&self) -> ProductionQuote<'_> {
        ProductionQuote::new(self)
    }

    /// Access company info endpoints with production features  
    pub fn company_info(&self) -> ProductionCompanyInfo<'_> {
        ProductionCompanyInfo::new(self)
    }

    // Add more endpoint accessors as needed...
}

/// Builder for production client
pub struct ProductionClientBuilder {
    config: ProductionConfig,
}

impl ProductionClientBuilder {
    pub fn new() -> Self {
        Self {
            config: ProductionConfig::default(),
        }
    }

    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.config.api_key = Secret::new(api_key.into());
        self
    }

    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.config.base_url = base_url.into();
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.config.timeout = timeout;
        self
    }

    pub fn rate_limit(mut self, rate_limit: RateLimitConfig) -> Self {
        self.config.rate_limit = rate_limit;
        self
    }

    pub fn pool_config(mut self, pool: PoolConfig) -> Self {
        self.config.pool = pool;
        self
    }

    pub fn retry_config(mut self, retry: RetryConfig) -> Self {
        self.config.retry = retry;
        self
    }

    pub fn cache_config(mut self, cache: CacheConfig) -> Self {
        self.config.cache = cache;
        self
    }

    pub fn enable_caching(mut self, enable: bool) -> Self {
        self.config.enable_caching = enable;
        self
    }

    pub fn enable_metrics(mut self, enable: bool) -> Self {
        self.config.enable_metrics = enable;
        self
    }

    pub fn enable_tracing(mut self, enable: bool) -> Self {
        self.config.enable_tracing = enable;
        self
    }

    pub async fn build(self) -> Result<ProductionFmpClient> {
        ProductionFmpClient::new(self.config).await
    }
}

impl Default for ProductionClientBuilder {
    fn default() -> Self {
        Self::new()
    }
}

// Production endpoint wrappers (examples)
pub struct ProductionQuote<'a> {
    client: &'a ProductionFmpClient,
}

impl<'a> ProductionQuote<'a> {
    fn new(client: &'a ProductionFmpClient) -> Self {
        Self { client }
    }

    pub async fn get_quote(&self, symbol: &str) -> Result<serde_json::Value> {
        self.client
            .get_with_query("quote", &[("symbol", symbol)])
            .await
    }
}

pub struct ProductionCompanyInfo<'a> {
    client: &'a ProductionFmpClient,
}

impl<'a> ProductionCompanyInfo<'a> {
    fn new(client: &'a ProductionFmpClient) -> Self {
        Self { client }
    }

    pub async fn get_profile(&self, symbol: &str) -> Result<serde_json::Value> {
        self.client
            .get_cached(&format!("/profile/{}", symbol), None)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_production_client_builder() {
        let config = ProductionConfig {
            api_key: Secret::new("test_key".to_string()),
            enable_caching: false,
            enable_metrics: false,
            enable_tracing: false,
            ..Default::default()
        };

        let client = ProductionFmpClient::new(config).await;
        assert!(client.is_ok());
    }

    #[tokio::test]
    async fn test_health_check() {
        let config = ProductionConfig {
            api_key: Secret::new("test_key".to_string()),
            enable_tracing: false,
            ..Default::default()
        };

        let client = ProductionFmpClient::new(config).await.unwrap();
        // Health check will fail without real API key, but should not panic
        let _result = client.health_check().await;
    }
}

#[cfg(test)]
mod debug_redaction {
    use super::*;

    #[test]
    fn debug_omits_api_key() {
        let config = ProductionConfig {
            api_key: Secret::new("SENTINEL_KEY".to_string()),
            base_url: "https://visible.example".to_string(),
            ..Default::default()
        };
        for text in [format!("{config:?}"), format!("{:?}", config.clone())] {
            assert!(!text.contains("SENTINEL_KEY"), "{text}");
            // control: a non-secret field still prints
            assert!(text.contains("https://visible.example"), "{text}");
        }
    }
}
