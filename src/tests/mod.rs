//! Crate-level unit tests
//!
//! These tests verify the library functionality without making actual API calls.
//! Endpoint request and decoding tests live beside each endpoint module.

use crate::models::common::Period;
use crate::FmpClient;

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn test_client_builder() {
        let client = FmpClient::builder()
            .api_key("test_key_123")
            .base_url("https://test.example.com")
            .build();

        assert!(client.is_ok());
        let client = client.unwrap();
        assert_eq!(client.api_key(), "test_key_123");
        assert_eq!(client.base_url(), "https://test.example.com");
    }

    #[test]
    fn test_client_missing_api_key() {
        // This should fail if FMP_API_KEY is not set
        unsafe {
            std::env::remove_var("FMP_API_KEY");
        }
        let result = FmpClient::new();

        if std::env::var("FMP_API_KEY").is_err() {
            assert!(result.is_err());
        }
    }

    #[test]
    fn test_url_building() {
        let client = FmpClient::builder().api_key("test").build().unwrap();

        assert_eq!(
            client.build_url("/quote"),
            "https://financialmodelingprep.com/stable/quote"
        );

        assert_eq!(
            client.build_url("quote"),
            "https://financialmodelingprep.com/stable/quote"
        );
    }

    #[test]
    fn test_period_display() {
        assert_eq!(Period::Annual.to_string(), "annual");
        assert_eq!(Period::Quarter.to_string(), "quarter");
    }
}
