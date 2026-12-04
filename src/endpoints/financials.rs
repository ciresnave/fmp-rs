//! Financial statements endpoints

use crate::client::FmpClient;
use crate::error::Result;
use crate::models::common::Period;
use crate::models::financials::{
    BalanceSheet, CashFlowStatement, FinancialAsReported, FinancialGrowth, FinancialRatios,
    IncomeStatement, KeyMetrics, RevenueGeographicSegmentation, RevenueProductSegmentation,
};
use serde::Serialize;

/// Financial statements API endpoints
pub struct Financials {
    client: FmpClient,
}

impl Financials {
    pub(crate) fn new(client: FmpClient) -> Self {
        Self { client }
    }

    /// Get income statements
    pub async fn get_income_statement(
        &self,
        symbol: &str,
        period: Period,
        limit: Option<u32>,
    ) -> Result<Vec<IncomeStatement>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            period: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/income-statement");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    period: &period.to_string(),
                    limit,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get balance sheet
    pub async fn get_balance_sheet(
        &self,
        symbol: &str,
        period: Period,
        limit: Option<u32>,
    ) -> Result<Vec<BalanceSheet>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            period: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/balance-sheet-statement");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    period: &period.to_string(),
                    limit,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get cash flow statement
    pub async fn get_cash_flow_statement(
        &self,
        symbol: &str,
        period: Period,
        limit: Option<u32>,
    ) -> Result<Vec<CashFlowStatement>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            period: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/cash-flow-statement");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    period: &period.to_string(),
                    limit,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get financial ratios
    pub async fn get_ratios(
        &self,
        symbol: &str,
        period: Period,
        limit: Option<u32>,
    ) -> Result<Vec<FinancialRatios>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            period: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/ratios");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    period: &period.to_string(),
                    limit,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get key metrics
    pub async fn get_key_metrics(
        &self,
        symbol: &str,
        period: Period,
        limit: Option<u32>,
    ) -> Result<Vec<KeyMetrics>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            period: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/key-metrics");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    period: &period.to_string(),
                    limit,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get key metrics TTM (Trailing Twelve Months)
    pub async fn get_key_metrics_ttm(&self, symbol: &str) -> Result<Vec<KeyMetrics>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url("/key-metrics-ttm");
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

    /// Get financial ratios TTM (Trailing Twelve Months)
    pub async fn get_ratios_ttm(&self, symbol: &str) -> Result<Vec<FinancialRatios>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            apikey: &'a str,
        }

        let url = self.client.build_url("/ratios-ttm");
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

    /// Get financial growth metrics
    ///
    /// Returns year-over-year and multi-year growth rates for key financial metrics.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    /// * `period` - Period (Annual or Quarter)
    /// * `limit` - Number of results (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::{FmpClient, models::common::Period};
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let growth = client.financials().get_financial_growth("AAPL", Period::Annual, Some(5)).await?;
    /// for g in growth {
    ///     println!("{}: Revenue growth: {:.2}%, Net income growth: {:.2}%",
    ///         g.date, g.revenue_growth * 100.0, g.net_income_growth * 100.0);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_financial_growth(
        &self,
        symbol: &str,
        period: Period,
        limit: Option<u32>,
    ) -> Result<Vec<FinancialGrowth>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            period: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/financial-growth");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    period: &period.to_string(),
                    limit,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get financial statement as reported (XBRL data)
    ///
    /// Returns financial statements as reported to the SEC with XBRL tags.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    /// * `period` - Period (Annual or Quarter)
    /// * `limit` - Number of results (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::{FmpClient, models::common::Period};
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let reported = client.financials().get_financial_as_reported("AAPL", Period::Annual, Some(1)).await?;
    /// for statement in reported {
    ///     println!("{}: {} fields reported", statement.date, statement.data.len());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_financial_as_reported(
        &self,
        symbol: &str,
        period: Period,
        limit: Option<u32>,
    ) -> Result<Vec<FinancialAsReported>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            period: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            limit: Option<u32>,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url("/financial-statement-full-as-reported");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    period: &period.to_string(),
                    limit,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get revenue product segmentation
    ///
    /// Returns revenue breakdown by product or service line.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    /// * `period` - Period (Annual or Quarter)
    /// * `structure` - "flat" for simple structure (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::{FmpClient, models::common::Period};
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let segments = client.financials().get_revenue_product_segmentation("AAPL", Period::Annual, None).await?;
    /// for seg in segments {
    ///     println!("{}: {} product segments", seg.date, seg.segments.len());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_revenue_product_segmentation(
        &self,
        symbol: &str,
        period: Period,
        structure: Option<&str>,
    ) -> Result<Vec<RevenueProductSegmentation>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            period: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            structure: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/revenue-product-segmentation");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    period: &period.to_string(),
                    structure,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get revenue geographic segmentation
    ///
    /// Returns revenue breakdown by geographic region.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    /// * `period` - Period (Annual or Quarter)
    /// * `structure` - "flat" for simple structure (optional)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::{FmpClient, models::common::Period};
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let segments = client.financials().get_revenue_geographic_segmentation("AAPL", Period::Annual, None).await?;
    /// for seg in segments {
    ///     println!("{}: {} geographic segments", seg.date, seg.segments.len());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_revenue_geographic_segmentation(
        &self,
        symbol: &str,
        period: Period,
        structure: Option<&str>,
    ) -> Result<Vec<RevenueGeographicSegmentation>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            period: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            structure: Option<&'a str>,
            apikey: &'a str,
        }

        let url = self.client.build_url("/revenue-geographic-segmentation");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    period: &period.to_string(),
                    structure,
                    apikey: self.client.api_key(),
                },
            )
            .await
    }

    /// Get full financial statement as reported (comprehensive XBRL data)
    ///
    /// Returns the complete set of as-reported financial data from SEC filings.
    /// This is more comprehensive than `get_financial_as_reported()`.
    ///
    /// # Arguments
    /// * `symbol` - Stock symbol (e.g., "AAPL")
    /// * `period` - Period (Annual or Quarter)
    ///
    /// # Example
    /// ```no_run
    /// # use fmp_rs::{FmpClient, models::common::Period};
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FmpClient::new()?;
    /// let statements = client.financials().get_financial_full_as_reported("AAPL", Period::Annual).await?;
    /// for stmt in statements.iter().take(1) {
    ///     println!("Date: {}, Period: {}", stmt.date, stmt.period);
    ///     println!("XBRL fields: {}", stmt.data.len());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_financial_full_as_reported(
        &self,
        symbol: &str,
        period: Period,
    ) -> Result<Vec<FinancialAsReported>> {
        #[derive(Serialize)]
        struct Query<'a> {
            symbol: &'a str,
            period: &'a str,
            apikey: &'a str,
        }

        let url = self
            .client
            .build_url("/financial-statement-full-as-reported");
        self.client
            .get_with_query(
                &url,
                &Query {
                    symbol,
                    period: &period.to_string(),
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

    fn income() -> Value {
        let mut row = json!({});
        for key in
            "date reportedCurrency cik fillingDate acceptedDate calendarYear period link finalLink"
                .split(' ')
        {
            row[key] = json!("x");
        }
        for key in "revenue costOfRevenue grossProfit researchAndDevelopmentExpenses generalAndAdministrativeExpenses sellingAndMarketingExpenses sellingGeneralAndAdministrativeExpenses otherExpenses operatingExpenses costAndExpenses interestIncome interestExpense depreciationAndAmortization ebitda operatingIncome totalOtherIncomeExpensesNet incomeBeforeTax incomeTaxExpense netIncome weightedAverageShsOut weightedAverageShsOutDil".split(' ') {
            row[key] = json!(7);
        }
        for key in "grossProfitRatio ebitdaRatio operatingIncomeRatio incomeBeforeTaxRatio netIncomeRatio eps epsDiluted".split(' ') {
            row[key] = json!(1.5);
        }
        row["symbol"] = json!("AAPL");
        json!([row])
    }

    fn balance() -> Value {
        let mut row = json!({});
        for key in
            "date reportedCurrency cik fillingDate acceptedDate calendarYear period link finalLink"
                .split(' ')
        {
            row[key] = json!("x");
        }
        for key in "cashAndCashEquivalents shortTermInvestments cashAndShortTermInvestments netReceivables inventory otherCurrentAssets totalCurrentAssets propertyPlantEquipmentNet goodwill intangibleAssets goodwillAndIntangibleAssets longTermInvestments taxAssets otherNonCurrentAssets totalNonCurrentAssets otherAssets totalAssets accountPayables shortTermDebt taxPayables deferredRevenue otherCurrentLiabilities totalCurrentLiabilities longTermDebt deferredRevenueNonCurrent deferredTaxLiabilitiesNonCurrent otherNonCurrentLiabilities totalNonCurrentLiabilities otherLiabilities capitalLeaseObligations totalLiabilities preferredStock commonStock retainedEarnings accumulatedOtherComprehensiveIncomeLoss othertotalStockholdersEquity totalStockholdersEquity totalEquity totalLiabilitiesAndStockholdersEquity minorityInterest totalLiabilitiesAndTotalEquity totalInvestments totalDebt netDebt".split(' ') {
            row[key] = json!(7);
        }
        row["symbol"] = json!("AAPL");
        json!([row])
    }

    fn cash_flow() -> Value {
        let mut row = json!({});
        for key in
            "date reportedCurrency cik fillingDate acceptedDate calendarYear period link finalLink"
                .split(' ')
        {
            row[key] = json!("x");
        }
        for key in "netIncome depreciationAndAmortization deferredIncomeTax stockBasedCompensation changeInWorkingCapital accountsReceivables inventory accountsPayables otherWorkingCapital otherNonCashItems netCashProvidedByOperatingActivities investmentsInPropertyPlantAndEquipment acquisitionsNet purchasesOfInvestments salesMaturitiesOfInvestments otherInvestingActivites netCashUsedForInvestingActivites debtRepayment commonStockIssued commonStockRepurchased dividendsPaid otherFinancingActivites netCashUsedProvidedByFinancingActivities effectOfForexChangesOnCash netChangeInCash cashAtEndOfPeriod cashAtBeginningOfPeriod operatingCashFlow capitalExpenditure freeCashFlow".split(' ') {
            row[key] = json!(7);
        }
        row["symbol"] = json!("AAPL");
        json!([row])
    }

    fn ratios() -> Value {
        let mut row = json!({});
        for key in "date calendarYear period".split(' ') {
            row[key] = json!("x");
        }
        for key in "currentRatio quickRatio cashRatio daysOfSalesOutstanding daysOfInventoryOutstanding operatingCycle daysOfPayablesOutstanding cashConversionCycle grossProfitMargin operatingProfitMargin pretaxProfitMargin netProfitMargin effectiveTaxRate returnOnAssets returnOnEquity returnOnCapitalEmployed netIncomePerEbt ebtPerEbit ebitPerRevenue debtRatio debtEquityRatio longTermDebtToCapitalization totalDebtToCapitalization interestCoverage cashFlowToDebtRatio companyEquityMultiplier receivablesTurnover payablesTurnover inventoryTurnover fixedAssetTurnover assetTurnover operatingCashFlowPerShare freeCashFlowPerShare cashPerShare payoutRatio operatingCashFlowSalesRatio freeCashFlowOperatingCashFlowRatio cashFlowCoverageRatios shortTermCoverageRatios capitalExpenditureCoverageRatio dividendPaidAndCapexCoverageRatio dividendPayoutRatio priceBookValueRatio priceToBookRatio priceToSalesRatio priceEarningsRatio priceToFreeCashFlowsRatio priceToOperatingCashFlowsRatio priceCashFlowRatio priceEarningsToGrowthRatio priceSalesRatio dividendYield enterpriseValueMultiple priceFairValue".split(' ') {
            row[key] = json!(1.5);
        }
        row["symbol"] = json!("AAPL");
        json!([row])
    }

    fn metrics() -> Value {
        let mut row = json!({});
        for key in "date calendarYear period".split(' ') {
            row[key] = json!("x");
        }
        for key in "marketCap enterpriseValue workingCapital tangibleAssetValue netCurrentAssetValue investedCapital averageReceivables averagePayables averageInventory".split(' ') {
            row[key] = json!(7);
        }
        for key in "revenuePerShare netIncomePerShare operatingCashFlowPerShare freeCashFlowPerShare cashPerShare bookValuePerShare tangibleBookValuePerShare shareholdersEquityPerShare interestDebtPerShare peRatio priceToSalesRatio pocfRatio pfcfRatio pbRatio ptbRatio evToSales enterpriseValueOverEbitda evToOperatingCashFlow evToFreeCashFlow earningsYield freeCashFlowYield debtToEquity debtToAssets netDebtToEbitda currentRatio interestCoverage incomeQuality dividendYield payoutRatio salesGeneralAndAdministrativeToRevenue researchAndDdevelopementToRevenue intangiblesToTotalAssets capexToOperatingCashFlow capexToRevenue capexToDepreciation stockBasedCompensationToRevenue grahamNumber roic returnOnTangibleAssets grahamNetNet daysSalesOutstanding daysPayablesOutstanding daysOfInventoryOnHand receivablesTurnover payablesTurnover inventoryTurnover roe capexPerShare".split(' ') {
            row[key] = json!(1.5);
        }
        row["symbol"] = json!("AAPL");
        json!([row])
    }

    fn growth() -> Value {
        let mut row = json!({});
        for key in "date period calendarYear".split(' ') {
            row[key] = json!("x");
        }
        for key in "revenueGrowth grossProfitGrowth ebitGrowth operatingIncomeGrowth netIncomeGrowth epsGrowth epsDilutedGrowth weightedAverageSharesGrowth weightedAverageSharesDilutedGrowth dividendsPerShareGrowth operatingCashFlowGrowth freeCashFlowGrowth tenYRevenueGrowthPerShare fiveYRevenueGrowthPerShare threeYRevenueGrowthPerShare tenYOperatingCfGrowthPerShare fiveYOperatingCfGrowthPerShare threeYOperatingCfGrowthPerShare tenYNetIncomeGrowthPerShare fiveYNetIncomeGrowthPerShare threeYNetIncomeGrowthPerShare tenYShareholdersEquityGrowthPerShare fiveYShareholdersEquityGrowthPerShare threeYShareholdersEquityGrowthPerShare tenYDividendPerShareGrowthPerShare fiveYDividendPerShareGrowthPerShare threeYDividendPerShareGrowthPerShare receivablesGrowth inventoryGrowth assetGrowth bookValuePerShareGrowth debtGrowth rdExpenseGrowth sgAExpensesGrowth".split(' ') {
            row[key] = json!(1.5);
        }
        row["symbol"] = json!("AAPL");
        json!([row])
    }

    fn reported() -> Value {
        let mut row = json!({});
        for key in "date period cik fillingDate acceptedDate calendarYear".split(' ') {
            row[key] = json!("x");
        }
        row["symbol"] = json!("AAPL");
        json!([row])
    }

    fn segments() -> Value {
        let mut row = json!({});
        for key in "date".split(' ') {
            row[key] = json!("x");
        }
        row["symbol"] = json!("AAPL");
        json!([row])
    }

    #[tokio::test]
    async fn test_get_income_statement() {
        let server = serve(
            "/income-statement",
            &[("symbol", "AAPL"), ("period", "annual"), ("limit", "5")],
            200,
            income(),
        )
        .await;
        let got = client(&server)
            .financials()
            .get_income_statement("AAPL", Period::Annual, Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_income_statement_quarterly() {
        let server = serve(
            "/income-statement",
            &[("symbol", "AAPL"), ("period", "quarter")],
            200,
            income(),
        )
        .await;
        let got = client(&server)
            .financials()
            .get_income_statement("AAPL", Period::Quarter, None)
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_balance_sheet() {
        let server = serve(
            "/balance-sheet-statement",
            &[("symbol", "AAPL"), ("period", "annual")],
            200,
            balance(),
        )
        .await;
        let got = client(&server)
            .financials()
            .get_balance_sheet("AAPL", Period::Annual, None)
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_cash_flow_statement() {
        let server = serve(
            "/cash-flow-statement",
            &[("symbol", "AAPL"), ("period", "quarter"), ("limit", "5")],
            200,
            cash_flow(),
        )
        .await;
        let got = client(&server)
            .financials()
            .get_cash_flow_statement("AAPL", Period::Quarter, Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_ratios() {
        let server = serve(
            "/ratios",
            &[("symbol", "AAPL"), ("period", "annual"), ("limit", "5")],
            200,
            ratios(),
        )
        .await;
        let got = client(&server)
            .financials()
            .get_ratios("AAPL", Period::Annual, Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_key_metrics() {
        let server = serve(
            "/key-metrics",
            &[("symbol", "AAPL"), ("period", "annual"), ("limit", "5")],
            200,
            metrics(),
        )
        .await;
        let got = client(&server)
            .financials()
            .get_key_metrics("AAPL", Period::Annual, Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_key_metrics_ttm() {
        let server = serve("/key-metrics-ttm", &[("symbol", "AAPL")], 200, metrics()).await;
        let got = client(&server)
            .financials()
            .get_key_metrics_ttm("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_ratios_ttm() {
        let server = serve("/ratios-ttm", &[("symbol", "AAPL")], 200, ratios()).await;
        let got = client(&server)
            .financials()
            .get_ratios_ttm("AAPL")
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_financial_growth() {
        let server = serve(
            "/financial-growth",
            &[("symbol", "AAPL"), ("period", "quarter"), ("limit", "5")],
            200,
            growth(),
        )
        .await;
        let got = client(&server)
            .financials()
            .get_financial_growth("AAPL", Period::Quarter, Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_financial_as_reported() {
        let server = serve(
            "/financial-statement-full-as-reported",
            &[("symbol", "AAPL"), ("period", "annual"), ("limit", "5")],
            200,
            reported(),
        )
        .await;
        let got = client(&server)
            .financials()
            .get_financial_as_reported("AAPL", Period::Annual, Some(5))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_financial_full_as_reported() {
        let server = serve(
            "/financial-statement-full-as-reported",
            &[("symbol", "AAPL"), ("period", "quarter")],
            200,
            reported(),
        )
        .await;
        let got = client(&server)
            .financials()
            .get_financial_full_as_reported("AAPL", Period::Quarter)
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_revenue_product_segmentation() {
        let server = serve(
            "/revenue-product-segmentation",
            &[
                ("symbol", "AAPL"),
                ("period", "annual"),
                ("structure", "flat"),
            ],
            200,
            segments(),
        )
        .await;
        let got = client(&server)
            .financials()
            .get_revenue_product_segmentation("AAPL", Period::Annual, Some("flat"))
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_get_revenue_geographic_segmentation() {
        let server = serve(
            "/revenue-geographic-segmentation",
            &[("symbol", "AAPL"), ("period", "annual")],
            200,
            segments(),
        )
        .await;
        let got = client(&server)
            .financials()
            .get_revenue_geographic_segmentation("AAPL", Period::Annual, None)
            .await
            .unwrap();
        assert_eq!(got[0].symbol, "AAPL");
    }

    #[tokio::test]
    async fn test_empty_symbol() {
        let server = serve("/key-metrics-ttm", &[("symbol", "")], 200, json!([])).await;
        let got = client(&server)
            .financials()
            .get_key_metrics_ttm("")
            .await
            .unwrap();
        assert!(got.is_empty());
    }

    #[tokio::test]
    async fn test_invalid_api_key() {
        let body = json!({"Error Message": "Invalid API KEY."});
        let server = serve("/ratios-ttm", &[], 401, body).await;
        let result = client(&server).financials().get_ratios_ttm("AAPL").await;
        assert!(result.is_err());
    }

    #[test]
    fn test_new() {
        let client = FmpClient::builder().api_key("test_key").build().unwrap();
        let _ = Financials::new(client);
    }
}
