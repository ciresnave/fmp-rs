//! Technical Indicators endpoints

use crate::{client::FmpClient, error::Result, models::technical_indicators::*};
use serde::Serialize;

/// Technical Indicators API endpoints
pub struct TechnicalIndicators {
    client: FmpClient,
}

impl TechnicalIndicators {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get Simple Moving Average (SMA)
    ///
    /// Returns SMA values for a symbol over specified period.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    /// * `period` - Period for calculation (e.g., 20)
    /// * `from` - Start date (optional, format: YYYY-MM-DD)
    /// * `to` - End date (optional, format: YYYY-MM-DD)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let sma = client.technical_indicators().get_sma("AAPL", 20, None, None).await?;
    /// for point in sma.iter().take(5) {
    ///     println!("{}: SMA20 = {:.2}", point.date, point.sma.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_sma(
        &self,
        symbol: &str,
        period: u32,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<SmaData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/daily/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get Exponential Moving Average (EMA)
    ///
    /// Returns EMA values for a symbol over specified period.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol
    /// * `period` - Period for calculation
    /// * `from` - Start date (optional)
    /// * `to` - End date (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let ema = client.technical_indicators().get_ema("AAPL", 12, None, None).await?;
    /// for point in ema.iter().take(5) {
    ///     println!("{}: EMA12 = {:.2}", point.date, point.ema.unwrap_or(0.0));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_ema(
        &self,
        symbol: &str,
        period: u32,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<EmaData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/ema/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get Weighted Moving Average (WMA)
    ///
    /// Returns WMA values for a symbol over specified period.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol
    /// * `period` - Period for calculation
    /// * `from` - Start date (optional)
    /// * `to` - End date (optional)
    pub async fn get_wma(
        &self,
        symbol: &str,
        period: u32,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<WmaData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/wma/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get Double Exponential Moving Average (DEMA)
    pub async fn get_dema(
        &self,
        symbol: &str,
        period: u32,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<DemaData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/dema/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get Triple Exponential Moving Average (TEMA)
    pub async fn get_tema(
        &self,
        symbol: &str,
        period: u32,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<TemaData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/tema/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get Relative Strength Index (RSI)
    ///
    /// Returns RSI values (0-100 scale) for momentum analysis.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let rsi = client.technical_indicators().get_rsi("AAPL", 14, None, None).await?;
    /// for point in rsi.iter().take(5) {
    ///     let rsi_val = point.rsi.unwrap_or(0.0);
    ///     let signal = if rsi_val > 70.0 { "Overbought" }
    ///                  else if rsi_val < 30.0 { "Oversold" }
    ///                  else { "Neutral" };
    ///     println!("{}: RSI = {:.1} ({})", point.date, rsi_val, signal);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_rsi(
        &self,
        symbol: &str,
        period: u32,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<RsiData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/rsi/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get Average Directional Index (ADX)
    pub async fn get_adx(
        &self,
        symbol: &str,
        period: u32,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<AdxData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/adx/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get standardized technical data
    pub async fn get_standardized(
        &self,
        symbol: &str,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<StandardizedIndicator>> {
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
            .build_url(&format!("/technical_indicator/standardized/{}", symbol));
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

    /// Get Williams %R indicator
    pub async fn get_williams_r(
        &self,
        symbol: &str,
        period: u32,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<WilliamsRData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/williams/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get Commodity Channel Index (CCI)
    pub async fn get_cci(
        &self,
        symbol: &str,
        period: u32,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<CciData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/cci/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get MACD (Moving Average Convergence Divergence)
    ///
    /// Returns MACD line, signal line, and histogram for trend analysis.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let macd = client.technical_indicators().get_macd("AAPL", 12, 26, 9, None, None).await?;
    /// for point in macd.iter().take(5) {
    ///     if let (Some(macd_val), Some(signal)) = (point.macd, point.signal) {
    ///         let signal_type = if macd_val > signal { "Bullish" } else { "Bearish" };
    ///         println!("{}: MACD={:.3}, Signal={:.3} ({})",
    ///             point.date, macd_val, signal, signal_type);
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_macd(
        &self,
        symbol: &str,
        fast_period: u32,
        slow_period: u32,
        signal_period: u32,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<MacdData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(rename = "fastPeriod")]
            fast_period: u32,
            #[serde(rename = "slowPeriod")]
            slow_period: u32,
            #[serde(rename = "signalPeriod")]
            signal_period: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/macd/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    fast_period,
                    slow_period,
                    signal_period,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get Stochastic Oscillator
    pub async fn get_stochastic(
        &self,
        symbol: &str,
        k_period: u32,
        d_period: u32,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<StochasticData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(rename = "kPeriod")]
            k_period: u32,
            #[serde(rename = "dPeriod")]
            d_period: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/stoch/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    k_period,
                    d_period,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get Bollinger Bands
    ///
    /// Returns upper band, middle band (SMA), and lower band for volatility analysis.
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::FmpClient;
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let bb = client.technical_indicators().get_bollinger_bands("AAPL", 20, 2.0, None, None).await?;
    /// for point in bb.iter().take(5) {
    ///     if let (Some(upper), Some(middle), Some(lower)) =
    ///         (point.upper_band, point.middle_band, point.lower_band) {
    ///         println!("{}: Upper={:.2}, Middle={:.2}, Lower={:.2}",
    ///             point.date, upper, middle, lower);
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_bollinger_bands(
        &self,
        symbol: &str,
        period: u32,
        std_dev: f64,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<BollingerBandsData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: u32,
            #[serde(rename = "stdDev")]
            std_dev: f64,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/bb/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
                    std_dev,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get Average True Range (ATR)
    pub async fn get_atr(
        &self,
        symbol: &str,
        period: u32,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<AtrData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/atr/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
                    from,
                    to,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get Aroon Indicator
    pub async fn get_aroon(
        &self,
        symbol: &str,
        period: u32,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<AroonData>> {
        #[derive(Serialize)]
        struct Query<'a> {
            period: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            from: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            to: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url(&format!("/technical_indicator/aroon/{}", symbol));
        self.client
            .get_with_query(
                &url,
                &Query {
                    period,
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
    async fn test_get_sma() {
        let server = serve(
            "/technical_indicator/daily/AAPL",
            &[("period", "10")],
            200,
            json!([{"date": "2024-01-02", "sma": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_sma("AAPL", 10, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].sma, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_ema() {
        let server = serve(
            "/technical_indicator/ema/AAPL",
            &[("period", "10")],
            200,
            json!([{"date": "2024-01-02", "ema": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_ema("AAPL", 10, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].ema, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_wma() {
        let server = serve(
            "/technical_indicator/wma/AAPL",
            &[("period", "10")],
            200,
            json!([{"date": "2024-01-02", "wma": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_wma("AAPL", 10, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].wma, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_dema() {
        let server = serve(
            "/technical_indicator/dema/AAPL",
            &[("period", "10")],
            200,
            json!([{"date": "2024-01-02", "dema": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_dema("AAPL", 10, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].dema, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_tema() {
        let server = serve(
            "/technical_indicator/tema/AAPL",
            &[("period", "10")],
            200,
            json!([{"date": "2024-01-02", "tema": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_tema("AAPL", 10, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].tema, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_rsi() {
        let server = serve(
            "/technical_indicator/rsi/AAPL",
            &[("period", "10")],
            200,
            json!([{"date": "2024-01-02", "rsi": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_rsi("AAPL", 10, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].rsi, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_adx() {
        let server = serve(
            "/technical_indicator/adx/AAPL",
            &[("period", "10")],
            200,
            json!([{"date": "2024-01-02", "adx": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_adx("AAPL", 10, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].adx, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_williams_r() {
        let server = serve(
            "/technical_indicator/williams/AAPL",
            &[("period", "10")],
            200,
            json!([{"date": "2024-01-02", "williamsR": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_williams_r("AAPL", 10, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].williams_r, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_cci() {
        let server = serve(
            "/technical_indicator/cci/AAPL",
            &[("period", "10")],
            200,
            json!([{"date": "2024-01-02", "cci": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_cci("AAPL", 10, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].cci, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_atr() {
        let server = serve(
            "/technical_indicator/atr/AAPL",
            &[("period", "10")],
            200,
            json!([{"date": "2024-01-02", "atr": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_atr("AAPL", 10, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].atr, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_aroon() {
        let server = serve(
            "/technical_indicator/aroon/AAPL",
            &[("period", "10")],
            200,
            json!([{"date": "2024-01-02", "aroonUp": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_aroon("AAPL", 10, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].aroon_up, Some(1.5));
    }

    #[tokio::test]
    async fn test_with_date_range() {
        let server = serve(
            "/technical_indicator/daily/AAPL",
            &[
                ("period", "10"),
                ("from", "2024-01-01"),
                ("to", "2024-12-31"),
            ],
            200,
            json!([{"date": "2024-01-02", "sma": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_sma("AAPL", 10, Some("2024-01-01"), Some("2024-12-31"))
            .await
            .unwrap();
        assert_eq!(got[0].sma, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_standardized() {
        let server = serve(
            "/technical_indicator/standardized/AAPL",
            &[("from", "2024-01-01"), ("to", "2024-12-31")],
            200,
            json!([{"date": "2024-01-02", "close": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_standardized("AAPL", Some("2024-01-01"), Some("2024-12-31"))
            .await
            .unwrap();
        assert_eq!(got[0].close, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_macd() {
        let server = serve(
            "/technical_indicator/macd/AAPL",
            &[
                ("fastPeriod", "12"),
                ("slowPeriod", "26"),
                ("signalPeriod", "9"),
            ],
            200,
            json!([{"date": "2024-01-02", "macd": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_macd("AAPL", 12, 26, 9, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].macd, Some(1.5));
    }

    #[tokio::test]
    async fn test_stochastic_oscillator() {
        let server = serve(
            "/technical_indicator/stoch/AAPL",
            &[("kPeriod", "14"), ("dPeriod", "3")],
            200,
            json!([{"date": "2024-01-02", "slowK": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_stochastic("AAPL", 14, 3, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].slow_k, Some(1.5));
    }

    #[tokio::test]
    async fn test_get_bollinger_bands() {
        let server = serve(
            "/technical_indicator/bb/AAPL",
            &[("period", "20"), ("stdDev", "2.5")],
            200,
            json!([{"date": "2024-01-02", "upperBand": 1.5}]),
        )
        .await;
        let got = client(&server)
            .technical_indicators()
            .get_bollinger_bands("AAPL", 20, 2.5, None, None)
            .await
            .unwrap();
        assert_eq!(got[0].upper_band, Some(1.5));
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let body = json!({"Error Message": "Invalid API KEY."});
        let server = serve("/technical_indicator/daily/AAPL", &[], 401, body).await;
        let result = client(&server)
            .technical_indicators()
            .get_sma("AAPL", 10, None, None)
            .await;
        assert!(result.is_err());
    }
}
