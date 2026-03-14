use crate::error::AppError;
use crate::models::asset::Asset;
use crate::models::disclosure::*;
use crate::models::securities_exemption::SecuritiesExemption;

/// Disclosure document templates for SEC filings
pub struct DisclosureTemplates;

impl DisclosureTemplates {
    /// Generate Form C template for Regulation Crowdfunding
    pub fn form_c_template(
        asset: &Asset,
        exemption: &SecuritiesExemption,
        data: &FormCData,
    ) -> Result<String, AppError> {
        let xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<edgarSubmission xmlns="http://www.sec.gov/edgar/formC">
    <submissionType>C</submissionType>
    <issuerInfo>
        <name>{}</name>
        <ein>{}</ein>
        <address>
            <street>{}</street>
            <city>{}</city>
            <state>{}</state>
            <zip>{}</zip>
            <country>{}</country>
        </address>
    </issuerInfo>
    <offeringInfo>
        <amount>{}</amount>
        <deadline>{}</deadline>
        <minimumInvestment>{}</minimumInvestment>
        <securityType>{}</securityType>
        <compensationToIntermediaries>0</compensationToIntermediaries>
    </offeringInfo>
    <useOfProceeds>
        <description>{}</description>
    </useOfProceeds>
    <financialStatements>
        <balanceSheet>
            <totalAssets>{}</totalAssets>
            <totalLiabilities>{}</totalLiabilities>
            <shareholdersEquity>{}</shareholdersEquity>
        </balanceSheet>
        <incomeStatement>
            <revenue>{}</revenue>
            <expenses>{}</expenses>
            <netIncome>{}</netIncome>
        </incomeStatement>
        <auditStatus>{}</auditStatus>
    </financialStatements>
    <riskFactors>
        {}
    </riskFactors>
</edgarSubmission>"#,
            escape_xml(&data.issuer_name),
            escape_xml(&data.issuer_ein),
            escape_xml(&data.issuer_address.street),
            escape_xml(&data.issuer_address.city),
            escape_xml(&data.issuer_address.state),
            escape_xml(&data.issuer_address.zip),
            escape_xml(&data.issuer_address.country),
            data.offering_amount,
            data.offering_deadline.format("%Y-%m-%d"),
            data.minimum_investment,
            escape_xml(&data.security_type),
            escape_xml(&data.use_of_proceeds),
            data.financial_statements.balance_sheet.total_assets,
            data.financial_statements.balance_sheet.total_liabilities,
            data.financial_statements.balance_sheet.shareholders_equity,
            data.financial_statements.income_statement.revenue,
            data.financial_statements.income_statement.expenses,
            data.financial_statements.income_statement.net_income,
            escape_xml(&data.financial_statements.audit_status),
            format_risk_factors(&data.risk_factors)
        );

        Ok(xml)
    }

    /// Generate Offering Circular template for Regulation A
    pub fn offering_circular_template(
        asset: &Asset,
        exemption: &SecuritiesExemption,
        data: &OfferingCircularData,
    ) -> Result<String, AppError> {
        let html = format!(
            r#"<!DOCTYPE html>
<html>
<head>
    <title>Offering Circular - {}</title>
    <style>
        body {{ font-family: Arial, sans-serif; margin: 40px; }}
        h1 {{ color: #333; }}
        .section {{ margin: 20px 0; }}
        .financial-table {{ border-collapse: collapse; width: 100%; }}
        .financial-table th, .financial-table td {{ border: 1px solid #ddd; padding: 8px; }}
    </style>
</head>
<body>
    <h1>OFFERING CIRCULAR</h1>
    <h2>{}</h2>
    
    <div class="section">
        <h3>Issuer Information</h3>
        <p><strong>Name:</strong> {}</p>
        <p><strong>EIN:</strong> {}</p>
        <p><strong>Address:</strong> {}, {}, {} {}</p>
    </div>
    
    <div class="section">
        <h3>Offering Details</h3>
        <p><strong>Regulation A Tier:</strong> {}</p>
        <p><strong>Maximum Offering Amount:</strong> ${}</p>
        <p><strong>Security Type:</strong> {}</p>
        <p><strong>Price Per Share:</strong> ${}</p>
    </div>
    
    <div class="section">
        <h3>Use of Proceeds</h3>
        <p>{}</p>
    </div>
    
    <div class="section">
        <h3>Business Description</h3>
        <p>{}</p>
    </div>
    
    <div class="section">
        <h3>Management Team</h3>
        {}
    </div>
    
    <div class="section">
        <h3>Financial Statements</h3>
        <table class="financial-table">
            <tr>
                <th>Balance Sheet</th>
                <th>Amount</th>
            </tr>
            <tr>
                <td>Total Assets</td>
                <td>${}</td>
            </tr>
            <tr>
                <td>Total Liabilities</td>
                <td>${}</td>
            </tr>
            <tr>
                <td>Shareholders' Equity</td>
                <td>${}</td>
            </tr>
        </table>
        
        <table class="financial-table" style="margin-top: 20px;">
            <tr>
                <th>Income Statement</th>
                <th>Amount</th>
            </tr>
            <tr>
                <td>Revenue</td>
                <td>${}</td>
            </tr>
            <tr>
                <td>Expenses</td>
                <td>${}</td>
            </tr>
            <tr>
                <td>Net Income</td>
                <td>${}</td>
            </tr>
        </table>
    </div>
    
    <div class="section">
        <h3>Risk Factors</h3>
        <ul>
            {}
        </ul>
    </div>
    
    <div class="section">
        <p><em>This offering circular has been filed with the SEC but has not yet been qualified. 
        The securities may not be sold nor may offers to buy be accepted before the offering statement is qualified.</em></p>
    </div>
</body>
</html>"#,
            escape_html(&data.issuer_name),
            escape_html(&data.issuer_name),
            escape_html(&data.issuer_name),
            escape_html(&data.issuer_ein),
            escape_html(&data.issuer_address.street),
            escape_html(&data.issuer_address.city),
            escape_html(&data.issuer_address.state),
            escape_html(&data.issuer_address.zip),
            escape_html(&data.tier),
            data.offering_amount,
            escape_html(&data.security_type),
            data.price_per_share,
            escape_html(&data.use_of_proceeds),
            escape_html(&data.business_description),
            format_management_team(&data.management_team),
            data.financial_statements.balance_sheet.total_assets,
            data.financial_statements.balance_sheet.total_liabilities,
            data.financial_statements.balance_sheet.shareholders_equity,
            data.financial_statements.income_statement.revenue,
            data.financial_statements.income_statement.expenses,
            data.financial_statements.income_statement.net_income,
            format_risk_factors_html(&data.risk_factors)
        );

        Ok(html)
    }

    /// Generate Annual Report template for Regulation A Tier 2
    pub fn annual_report_template(
        asset: &Asset,
        data: &PeriodicReportData,
    ) -> Result<String, AppError> {
        let html = format!(
            r#"<!DOCTYPE html>
<html>
<head>
    <title>Annual Report - {}</title>
    <style>
        body {{ font-family: Arial, sans-serif; margin: 40px; }}
        h1 {{ color: #333; }}
        .section {{ margin: 20px 0; }}
        .financial-table {{ border-collapse: collapse; width: 100%; }}
        .financial-table th, .financial-table td {{ border: 1px solid #ddd; padding: 8px; }}
    </style>
</head>
<body>
    <h1>ANNUAL REPORT</h1>
    <h2>{}</h2>
    <p><strong>Reporting Period:</strong> {}</p>
    
    <div class="section">
        <h3>Financial Statements</h3>
        <table class="financial-table">
            <tr>
                <th>Balance Sheet</th>
                <th>Amount</th>
            </tr>
            <tr>
                <td>Total Assets</td>
                <td>${}</td>
            </tr>
            <tr>
                <td>Total Liabilities</td>
                <td>${}</td>
            </tr>
            <tr>
                <td>Shareholders' Equity</td>
                <td>${}</td>
            </tr>
        </table>
        
        <table class="financial-table" style="margin-top: 20px;">
            <tr>
                <th>Income Statement</th>
                <th>Amount</th>
            </tr>
            <tr>
                <td>Revenue</td>
                <td>${}</td>
            </tr>
            <tr>
                <td>Expenses</td>
                <td>${}</td>
            </tr>
            <tr>
                <td>Net Income</td>
                <td>${}</td>
            </tr>
        </table>
        
        <table class="financial-table" style="margin-top: 20px;">
            <tr>
                <th>Cash Flow Statement</th>
                <th>Amount</th>
            </tr>
            <tr>
                <td>Operating Activities</td>
                <td>${}</td>
            </tr>
            <tr>
                <td>Investing Activities</td>
                <td>${}</td>
            </tr>
            <tr>
                <td>Financing Activities</td>
                <td>${}</td>
            </tr>
            <tr>
                <td>Net Cash Flow</td>
                <td>${}</td>
            </tr>
        </table>
    </div>
    
    <div class="section">
        <h3>Management's Discussion and Analysis</h3>
        <p>{}</p>
    </div>
    
    <div class="section">
        <h3>Material Changes</h3>
        <ul>
            {}
        </ul>
    </div>
    
    <div class="section">
        <h3>Legal Proceedings</h3>
        <ul>
            {}
        </ul>
    </div>
</body>
</html>"#,
            escape_html(&data.issuer_name),
            escape_html(&data.issuer_name),
            escape_html(&data.reporting_period),
            data.financial_statements.balance_sheet.total_assets,
            data.financial_statements.balance_sheet.total_liabilities,
            data.financial_statements.balance_sheet.shareholders_equity,
            data.financial_statements.income_statement.revenue,
            data.financial_statements.income_statement.expenses,
            data.financial_statements.income_statement.net_income,
            data.financial_statements.cash_flow_statement.operating_activities,
            data.financial_statements.cash_flow_statement.investing_activities,
            data.financial_statements.cash_flow_statement.financing_activities,
            data.financial_statements.cash_flow_statement.net_cash_flow,
            escape_html(&data.management_discussion),
            format_list_items(&data.material_changes),
            format_list_items(&data.legal_proceedings)
        );

        Ok(html)
    }

    /// Generate Semi-Annual Report template for Regulation A Tier 2
    pub fn semi_annual_report_template(
        asset: &Asset,
        data: &PeriodicReportData,
    ) -> Result<String, AppError> {
        // Similar to annual report but for 6-month period
        Self::annual_report_template(asset, data)
    }

    /// Generate Material Event disclosure template
    pub fn material_event_template(
        asset: &Asset,
        data: &MaterialEventDisclosureData,
    ) -> Result<String, AppError> {
        let html = format!(
            r#"<!DOCTYPE html>
<html>
<head>
    <title>Material Event Disclosure - {}</title>
    <style>
        body {{ font-family: Arial, sans-serif; margin: 40px; }}
        h1 {{ color: #333; }}
        .section {{ margin: 20px 0; }}
        .alert {{ background-color: #fff3cd; padding: 15px; border-left: 4px solid #ffc107; }}
    </style>
</head>
<body>
    <h1>MATERIAL EVENT DISCLOSURE</h1>
    <h2>{}</h2>
    
    <div class="alert">
        <p><strong>Event Type:</strong> {:?}</p>
        <p><strong>Event Date:</strong> {}</p>
    </div>
    
    <div class="section">
        <h3>Event Description</h3>
        <p>{}</p>
    </div>
    
    <div class="section">
        <h3>Impact Analysis</h3>
        <p>{}</p>
    </div>
    
    <div class="section">
        <h3>Remedial Actions</h3>
        <ul>
            {}
        </ul>
    </div>
    
    <div class="section">
        <p><em>This material event disclosure is filed pursuant to ongoing disclosure obligations 
        under Regulation A or Regulation Crowdfunding.</em></p>
    </div>
</body>
</html>"#,
            escape_html(&data.issuer_name),
            escape_html(&data.issuer_name),
            data.event_type,
            data.event_date.format("%Y-%m-%d"),
            escape_html(&data.event_description),
            escape_html(&data.impact_analysis),
            format_list_items(&data.remedial_actions)
        );

        Ok(html)
    }
}

// Helper functions
fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn format_risk_factors(factors: &[String]) -> String {
    factors
        .iter()
        .map(|f| format!("        <riskFactor>{}</riskFactor>", escape_xml(f)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_risk_factors_html(factors: &[String]) -> String {
    factors
        .iter()
        .map(|f| format!("<li>{}</li>", escape_html(f)))
        .collect::<Vec<_>>()
        .join("\n            ")
}

fn format_management_team(team: &[ManagementMember]) -> String {
    team.iter()
        .map(|m| {
            format!(
                "<div><h4>{} - {}</h4><p>{}</p></div>",
                escape_html(&m.name),
                escape_html(&m.title),
                escape_html(&m.biography)
            )
        })
        .collect::<Vec<_>>()
        .join("\n        ")
}

fn format_list_items(items: &[String]) -> String {
    if items.is_empty() {
        "<li>None</li>".to_string()
    } else {
        items
            .iter()
            .map(|item| format!("<li>{}</li>", escape_html(item)))
            .collect::<Vec<_>>()
            .join("\n            ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use rust_decimal_macros::dec;

    #[test]
    fn test_escape_xml() {
        assert_eq!(escape_xml("Test & <Company>"), "Test &amp; &lt;Company&gt;");
    }

    #[test]
    fn test_escape_html() {
        assert_eq!(escape_html("Test & <Company>"), "Test &amp; &lt;Company&gt;");
    }

    #[test]
    fn test_format_risk_factors() {
        let factors = vec!["Risk 1".to_string(), "Risk 2".to_string()];
        let result = format_risk_factors(&factors);
        assert!(result.contains("<riskFactor>Risk 1</riskFactor>"));
        assert!(result.contains("<riskFactor>Risk 2</riskFactor>"));
    }
}
