use crate::models::{BankAccount, BankTransaction, Contact, Expense, Invoice, PaginatedResponse, VatReturn};

/// Error type for FreeAgent API calls.
#[derive(Debug)]
pub enum ApiError {
    Http(reqwest::Error),
    Unauthorized,
    NotFound,
    Parse(String),
    Other(String),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::Http(e) => write!(f, "HTTP error: {}", e),
            ApiError::Unauthorized => write!(f, "Unauthorized - check your token"),
            ApiError::NotFound => write!(f, "Resource not found"),
            ApiError::Parse(msg) => write!(f, "Parse error: {}", msg),
            ApiError::Other(msg) => write!(f, "{}", msg),
        }
    }
}

/// HTTP client for the FreeAgent API v2.
pub struct FreeAgentClient {
    pub base_url: String,
    auth_token: Option<String>,
    http: reqwest::Client,
}

impl FreeAgentClient {
    /// Create a new client without authentication (for testing).
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.to_string(),
            auth_token: None,
            http: reqwest::Client::new(),
        }
    }

    /// Create a client with an OAuth bearer token.
    pub fn with_token(base_url: &str, token: String) -> Self {
        Self {
            base_url: base_url.to_string(),
            auth_token: Some(token),
            http: reqwest::Client::new(),
        }
    }

    /// Return the Authorization header value if a token is configured.
    pub fn auth_header(&self) -> Option<String> {
        self.auth_token.as_ref().map(|t| format!("Bearer {}", t))
    }

    // --- Internal helpers ---

    /// Build a GET request with auth header attached.
    fn get_request(&self, url: &str) -> reqwest::RequestBuilder {
        let mut req = self.http.get(url);
        if let Some(ref token) = self.auth_token {
            req = req.header("Authorization", format!("Bearer {}", token));
        }
        req
    }

    /// Execute a request and check status, returning an error for non-success responses.
    async fn check_response(
        &self,
        response: reqwest::Response,
    ) -> Result<reqwest::Response, ApiError> {
        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(ApiError::Unauthorized);
        }
        if status == reqwest::StatusCode::NOT_FOUND {
            return Err(ApiError::NotFound);
        }
        if !status.is_success() {
            let _body = response.text().await.unwrap_or_default();
            return Err(ApiError::Other(format!("HTTP {}", status)));
        }
        Ok(response)
    }

    /// Fetch a paginated list from the given endpoint.
    async fn fetch_paginated<T: serde::de::DeserializeOwned>(
        &self,
        endpoint: &str,
        page: i64,
    ) -> Result<PaginatedResponse<T>, ApiError> {
        let url = format!("{}/{}?page={}", self.base_url, endpoint, page);
        let request = self.get_request(&url);
        let response = request.send().await.map_err(ApiError::Http)?;
        let response = self.check_response(response).await?;
        response.json().await.map_err(|e| ApiError::Parse(e.to_string()))
    }

    /// Fetch a single item wrapped in {\"item\": {...}} from the given endpoint.
    async fn get_single<T: serde::de::DeserializeOwned>(
        &self,
        endpoint: &str,
        id: &str,
        type_name: &str,
    ) -> Result<T, ApiError> {
        let url = format!("{}/{}/{}", self.base_url, endpoint, id);
        let request = self.get_request(&url);
        let response = request.send().await.map_err(ApiError::Http)?;
        let response = self.check_response(response).await?;

        let json: serde_json::Value =
            response.json().await.map_err(|e| ApiError::Parse(e.to_string()))?;

        let item = json
            .get("item")
            .ok_or_else(|| ApiError::Parse(format!("No 'item' in {} response", type_name)))?;

        serde_json::from_value(item.clone())
            .map_err(|e| ApiError::Parse(format!("Failed to parse {}: {}", type_name, e)))
    }

    // --- Public API ---

    /// Fetch bank transactions from FreeAgent API with pagination metadata.
    pub async fn fetch_bank_transactions(
        &self,
        page: i64,
        per_page: Option<i64>,
    ) -> Result<PaginatedResponse<BankTransaction>, ApiError> {
        let url = match per_page {
            Some(pp) => format!(
                "{}/bank_transactions?page={}&per_page={}",
                self.base_url, page, pp
            ),
            None => format!("{}/bank_transactions?page={}", self.base_url, page),
        };

        let request = self.get_request(&url);
        let response = request.send().await.map_err(ApiError::Http)?;
        let response = self.check_response(response).await?;
        response.json().await.map_err(|e| ApiError::Parse(e.to_string()))
    }

    /// Fetch a single bank transaction by ID.
    pub async fn get_bank_transaction(
        &self,
        id: &str,
    ) -> Result<BankTransaction, ApiError> {
        self.get_single("bank_transactions", id, "transaction").await
    }

    /// Fetch bank accounts from FreeAgent API.
    pub async fn fetch_bank_accounts(
        &self,
        page: i64,
    ) -> Result<PaginatedResponse<BankAccount>, ApiError> {
        self.fetch_paginated("bank_accounts", page).await
    }

    /// Fetch contacts from FreeAgent API.
    pub async fn fetch_contacts(
        &self,
        page: i64,
    ) -> Result<PaginatedResponse<Contact>, ApiError> {
        self.fetch_paginated("contacts", page).await
    }

    /// Fetch a single contact by ID.
    pub async fn get_contact(&self, id: &str) -> Result<Contact, ApiError> {
        self.get_single("contacts", id, "contact").await
    }

    /// Fetch invoices from FreeAgent API.
    pub async fn fetch_invoices(
        &self,
        page: i64,
    ) -> Result<PaginatedResponse<Invoice>, ApiError> {
        self.fetch_paginated("invoices", page).await
    }

    /// Fetch a single invoice by ID.
    pub async fn get_invoice(&self, id: &str) -> Result<Invoice, ApiError> {
        self.get_single("invoices", id, "invoice").await
    }

    /// Fetch expenses from FreeAgent API.
    pub async fn fetch_expenses(
        &self,
        page: i64,
    ) -> Result<PaginatedResponse<Expense>, ApiError> {
        self.fetch_paginated("expenses", page).await
    }

    /// Fetch a single expense by ID.
    pub async fn get_expense(&self, id: &str) -> Result<Expense, ApiError> {
        self.get_single("expenses", id, "expense").await
    }

    /// Fetch VAT returns from FreeAgent API.
    pub async fn fetch_vat_returns(
        &self,
        page: i64,
    ) -> Result<PaginatedResponse<VatReturn>, ApiError> {
        self.fetch_paginated("vat/returns", page).await
    }

    /// Fetch a single VAT return by ID.
    pub async fn get_vat_return(&self, id: &str) -> Result<VatReturn, ApiError> {
        self.get_single("vat/returns", id, "vat return").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_builds_request_url() {
        let client = FreeAgentClient::new("https://api.sandbox.freeagent.com/v2");
        assert_eq!(client.base_url, "https://api.sandbox.freeagent.com/v2");
    }

    #[test]
    fn test_auth_header_is_set() {
        let client = FreeAgentClient::with_token(
            "https://api.sandbox.freeagent.com/v2",
            "test-token-123".to_string(),
        );
        assert_eq!(
            client.auth_header(),
            Some("Bearer test-token-123".to_string())
        );
    }

    #[test]
    fn test_auth_header_none_without_token() {
        let client = FreeAgentClient::new("https://api.sandbox.freeagent.com/v2");
        assert!(client.auth_header().is_none());
    }

    #[tokio::test]
    async fn test_fetch_bank_transactions_returns_parsed_list() {
        let mock_response = serde_json::json!({
            "items": [
                {
                    "url": "https://api.freeagent.com/v2/company/bank_accounts/1/bank_transactions/10",
                    "amount": "-50.00",
                    "bank_account": "https://api.freeagent.com/v2/company/bank_accounts/1",
                    "dated_on": "2024-03-01",
                    "description": "Test transaction",
                    "full_description": null,
                    "uploaded_at": null,
                    "unexplained_amount": "-50.00",
                    "is_manual": false,
                    "transaction_id": null,
                    "created_at": null,
                    "updated_at": null,
                    "matching_transactions_count": 0
                }
            ],
            "total_count": 1,
            "page_count": 1,
            "current_page": 1
        });

        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let resp = client.fetch_bank_transactions(1, None).await.unwrap();

        assert_eq!(resp.items.len(), 1);
        assert_eq!(resp.items[0].amount, "-50.00");
        assert_eq!(resp.items[0].description, Some("Test transaction".to_string()));
        assert_eq!(resp.total_count, 1);
    }

    #[tokio::test]
    async fn test_fetch_bank_transactions_returns_unauthorized_error() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .respond_with(wiremock::ResponseTemplate::new(401))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "bad-token".to_string());
        let result = client.fetch_bank_transactions(1, None).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ApiError::Unauthorized));
    }

    #[tokio::test]
    async fn test_fetch_bank_transactions_handles_empty_items() {
        let mock_response = serde_json::json!({
            "items": [],
            "total_count": 0,
            "page_count": 0,
            "current_page": 1
        });

        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let resp = client.fetch_bank_transactions(1, None).await.unwrap();

        assert!(resp.items.is_empty());
    }

    #[tokio::test]
    async fn test_get_bank_transaction_returns_single_item() {
        let mock_response = serde_json::json!({
            "item": {
                "url": "https://api.freeagent.com/v2/company/bank_accounts/1/bank_transactions/42",
                "amount": "100.00",
                "bank_account": "https://api.freeagent.com/v2/company/bank_accounts/1",
                "dated_on": "2024-05-10",
                "description": "Incoming payment",
                "full_description": null,
                "uploaded_at": null,
                "unexplained_amount": null,
                "is_manual": true,
                "transaction_id": null,
                "created_at": null,
                "updated_at": null,
                "matching_transactions_count": 0
            }
        });

        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path("/bank_transactions/42"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let tx = client.get_bank_transaction("42").await.unwrap();

        assert_eq!(tx.amount, "100.00");
        assert_eq!(tx.description, Some("Incoming payment".to_string()));
        assert!(tx.is_manual);
    }

    #[tokio::test]
    async fn test_get_bank_transaction_returns_not_found() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .respond_with(wiremock::ResponseTemplate::new(404))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let result = client.get_bank_transaction("999").await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ApiError::NotFound));
    }

    #[tokio::test]
    async fn test_fetch_bank_accounts_returns_parsed_list() {
        let mock_response = serde_json::json!({
            "items": [
                {
                    "url": "https://api.freeagent.com/v2/company/bank_accounts/1",
                    "name": "Main Account",
                    "account_number": "12345678",
                    "currency": "GBP"
                }
            ],
            "total_count": 1,
            "page_count": 1,
            "current_page": 1
        });

        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path("/bank_accounts"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let resp = client.fetch_bank_accounts(1).await.unwrap();

        assert_eq!(resp.items.len(), 1);
        assert_eq!(resp.items[0].name, "Main Account");
        assert_eq!(resp.total_count, 1);
    }

    #[tokio::test]
    async fn test_fetch_contacts_returns_parsed_list() {
        let mock_response = serde_json::json!({
            "items": [
                {
                    "url": "https://api.freeagent.com/v2/company/contacts/5",
                    "name": "Supplier Ltd",
                    "is_business": true
                }
            ],
            "total_count": 3,
            "page_count": 1,
            "current_page": 1
        });

        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path("/contacts"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let resp = client.fetch_contacts(1).await.unwrap();

        assert_eq!(resp.items.len(), 1);
        assert_eq!(resp.items[0].name, "Supplier Ltd");
    }

    #[tokio::test]
    async fn test_get_contact_returns_single_item() {
        let mock_response = serde_json::json!({
            "item": {
                "url": "https://api.freeagent.com/v2/company/contacts/25",
                "name": "Acme Supplier",
                "is_business": true
            }
        });

        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path("/contacts/25"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let contact = client.get_contact("25").await.unwrap();

        assert_eq!(contact.name, "Acme Supplier");
        assert!(contact.is_business);
    }

    #[tokio::test]
    async fn test_get_contact_returns_not_found() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path("/contacts/999"))
            .respond_with(wiremock::ResponseTemplate::new(404))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let result = client.get_contact("999").await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ApiError::NotFound));
    }

    #[tokio::test]
    async fn test_fetch_invoices_returns_parsed_list() {
        let mock_response = serde_json::json!({
            "items": [
                {
                    "url": "https://api.freeagent.com/v2/company/invoices/10",
                    "number": "INV-001",
                    "contact_name": "Acme Corp",
                    "is_credit_note": false,
                    "status": "OPEN"
                }
            ],
            "total_count": 2,
            "page_count": 1,
            "current_page": 1
        });

        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path("/invoices"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let resp = client.fetch_invoices(1).await.unwrap();

        assert_eq!(resp.items.len(), 1);
        assert_eq!(resp.items[0].number, "INV-001");
    }

    #[tokio::test]
    async fn test_get_invoice_returns_single_item() {
        let mock_response = serde_json::json!({
            "item": {
                "url": "https://api.freeagent.com/v2/company/invoices/50",
                "number": "INV-042",
                "contact_name": "Big Corp",
                "is_credit_note": false,
                "status": "PAID"
            }
        });

        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path("/invoices/50"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let inv = client.get_invoice("50").await.unwrap();

        assert_eq!(inv.number, "INV-042");
        assert_eq!(inv.contact_name, "Big Corp");
        assert_eq!(inv.status, "PAID");
    }

    #[tokio::test]
    async fn test_get_invoice_returns_not_found() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .respond_with(wiremock::ResponseTemplate::new(404))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let result = client.get_invoice("999").await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ApiError::NotFound));
    }

    #[tokio::test]
    async fn test_fetch_expenses_returns_parsed_list() {
        let mock_response = serde_json::json!({
            "items": [
                {
                    "url": "https://api.freeagent.com/v2/company/expenses/1",
                    "user": "https://api.freeagent.com/v2/users/1",
                    "category": "Travel",
                    "dated_on": "2024-06-15",
                    "currency": "GBP",
                    "gross_value": "45.00",
                    "native_gross_value": "45.00",
                    "sales_tax_status": "TAXABLE",
                    "description": "Flight tickets",
                    "receipt_reference": "REC-456"
                }
            ],
            "total_count": 5,
            "page_count": 1,
            "current_page": 1
        });

        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path("/expenses"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let resp = client.fetch_expenses(1).await.unwrap();

        assert_eq!(resp.items.len(), 1);
        assert_eq!(resp.items[0].gross_value, Some("45.00".to_string()));
        assert_eq!(resp.total_count, 5);
    }

    #[tokio::test]
    async fn test_get_expense_returns_single_item() {
        let mock_response = serde_json::json!({
            "item": {
                "url": "https://api.freeagent.com/v2/company/expenses/99",
                "user": "https://api.freeagent.com/v2/users/1",
                "category": "Office supplies",
                "dated_on": "2024-07-15",
                "currency": "GBP",
                "gross_value": "30.00",
                "native_gross_value": "30.00",
                "sales_tax_rate": "20.0",
                "sales_tax_value": "5.00",
                "native_sales_tax_value": "5.00",
                "sales_tax_status": "TAXABLE",
                "ec_status": "UK",
                "description": "Printer paper",
                "receipt_reference": "REC-789"
            }
        });

        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path("/expenses/99"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let exp = client.get_expense("99").await.unwrap();

        assert_eq!(exp.gross_value, Some("30.00".to_string()));
        assert_eq!(exp.description, Some("Printer paper".to_string()));
    }

    #[tokio::test]
    async fn test_get_expense_returns_not_found() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .respond_with(wiremock::ResponseTemplate::new(404))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let result = client.get_expense("999").await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ApiError::NotFound));
    }

    #[tokio::test]
    async fn test_fetch_vat_returns_returns_parsed_list() {
        let mock_response = serde_json::json!({
            "items": [
                {
                    "url": "https://api.freeagent.com/v2/company/vat/returns/1",
                    "period_start": "2024-01-01",
                    "period_end": "2024-03-31",
                    "vat_return_period": "Q1 2024",
                    "status": "SUBMITTED",
                    "tax_due": "1250.00",
                    "filing_deadline": "2024-04-07",
                    "filing_date": "2024-04-01",
                    "payment_deadline": "2024-04-07",
                    "payment_date": "2024-04-05",
                    "payment_amount": "1250.00"
                }
            ],
            "total_count": 3,
            "page_count": 1,
            "current_page": 1
        });

        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path("/vat/returns"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let resp = client.fetch_vat_returns(1).await.unwrap();

        assert_eq!(resp.items.len(), 1);
        assert_eq!(resp.items[0].period_start, "2024-01-01");
        assert_eq!(resp.items[0].status, "SUBMITTED");
        assert_eq!(resp.total_count, 3);
    }

    #[tokio::test]
    async fn test_get_vat_return_returns_single_item() {
        let mock_response = serde_json::json!({
            "item": {
                "url": "https://api.freeagent.com/v2/company/vat/returns/5",
                "period_start": "2024-04-01",
                "period_end": "2024-06-30",
                "vat_return_period": "Q2 2024",
                "status": "DRAFT",
                "tax_due": null,
                "filing_deadline": null,
                "filing_date": null,
                "payment_deadline": null,
                "payment_date": null,
                "payment_amount": null
            }
        });

        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path("/vat/returns/5"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let vr = client.get_vat_return("5").await.unwrap();

        assert_eq!(vr.period_start, "2024-04-01");
        assert_eq!(vr.status, "DRAFT");
        assert!(vr.tax_due.is_none());
    }

    #[tokio::test]
    async fn test_get_vat_return_returns_not_found() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .respond_with(wiremock::ResponseTemplate::new(404))
            .mount(&server)
            .await;

        let client = FreeAgentClient::with_token(&server.uri(), "token".to_string());
        let result = client.get_vat_return("999").await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ApiError::NotFound));
    }
}
