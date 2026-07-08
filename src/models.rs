use serde::{Deserialize, Serialize};
use rmcp::schemars::JsonSchema;

/// Bank transaction as returned by FreeAgent API v2.
/// Fields match the official spec 1:1 at https://dev.freeagent.com/docs/bank_transactions
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
pub struct BankTransaction {
    pub url: String,
    pub amount: String,
    pub bank_account: String,
    pub dated_on: String,
    pub description: Option<String>,
    pub full_description: Option<String>,
    pub uploaded_at: Option<String>,
    pub unexplained_amount: Option<String>,
    pub is_manual: bool,
    pub transaction_id: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub matching_transactions_count: i64,
}

/// Paginated response envelope from FreeAgent API.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    #[serde(rename = "total_count")]
    pub total_count: i64,
    #[serde(rename = "page_count")]
    pub page_count: i64,
    #[serde(rename = "current_page")]
    pub current_page: i64,
}

/// Request to fetch bank transactions with pagination.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
pub struct BankTransactionsRequest {
    pub page: Option<i64>,
    #[serde(rename = "per_page")]
    pub per_page: Option<i64>,
}

/// Request to fetch a single bank transaction by ID.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
pub struct BankTransactionIdRequest {
    pub id: String,
}

/// Bank account as returned by FreeAgent API v2.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
pub struct BankAccount {
    pub url: String,
    pub name: String,
    #[serde(rename = "account_number")]
    pub account_number: Option<String>,
    pub currency: String,
}

/// Request to list bank accounts.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
pub struct BankAccountsRequest {
    pub page: Option<i64>,
}

/// Contact as returned by FreeAgent API v2 (customers and suppliers).
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
pub struct Contact {
    pub url: String,
    pub name: String,
    #[serde(rename = "is_business")]
    pub is_business: bool,
}

/// Request to list contacts.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
pub struct ContactsRequest {
    pub page: Option<i64>,
}

/// Invoice as returned by FreeAgent API v2.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
pub struct Invoice {
    pub url: String,
    pub number: String,
    pub contact_name: String,
    #[serde(rename = "is_credit_note")]
    pub is_credit_note: bool,
    pub status: String,
}

/// Request to list invoices.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
pub struct InvoicesRequest {
    pub page: Option<i64>,
}

/// Request to fetch a single expense by ID.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
pub struct ExpenseIdRequest {
    pub id: String,
}

/// Request to fetch a single invoice by ID.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
pub struct InvoiceIdRequest {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Expense {
    pub url: String,
    pub user: String,
    pub category: String,
    pub dated_on: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gross_value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub native_gross_value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sales_tax_rate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sales_tax_value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub native_sales_tax_value: Option<String>,
    #[serde(rename = "sales_tax_status", skip_serializing_if = "Option::is_none")]
    pub sales_tax_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ec_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "receipt_reference", skip_serializing_if = "Option::is_none")]
    pub receipt_reference: Option<String>,
}

/// VAT return as returned by FreeAgent API v2.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct VatReturn {
    pub url: String,
    #[serde(rename = "period_start")]
    pub period_start: String,
    #[serde(rename = "period_end")]
    pub period_end: String,
    #[serde(rename = "vat_return_period")]
    pub vat_return_period: String,
    pub status: String,
    #[serde(rename = "tax_due")]
    pub tax_due: Option<String>,
    #[serde(rename = "filing_deadline")]
    pub filing_deadline: Option<String>,
    #[serde(rename = "filing_date")]
    pub filing_date: Option<String>,
    #[serde(rename = "payment_deadline")]
    pub payment_deadline: Option<String>,
    #[serde(rename = "payment_date")]
    pub payment_date: Option<String>,
    #[serde(rename = "payment_amount")]
    pub payment_amount: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bank_transaction_deserializes_from_freeagent_response() {
        let json = r#"{
            "url": "https://api.freeagent.com/v2/company/bank_accounts/123/bank_transactions/456",
            "amount": "-25.50",
            "bank_account": "https://api.freeagent.com/v2/company/bank_accounts/123",
            "dated_on": "2024-01-15",
            "description": "Amazon purchase",
            "full_description": "Debit of £25.50 from Amazon",
            "uploaded_at": "2024-01-16T10:30:00Z",
            "unexplained_amount": "-25.50",
            "is_manual": false,
            "transaction_id": "tx_abc123",
            "created_at": "2024-01-16T10:30:00Z",
            "updated_at": "2024-01-16T10:30:00Z",
            "matching_transactions_count": 3
        }"#;

        let tx: BankTransaction = serde_json::from_str(json).expect("Failed to deserialize");
        assert_eq!(
            tx.url,
            "https://api.freeagent.com/v2/company/bank_accounts/123/bank_transactions/456"
        );
        assert_eq!(tx.amount, "-25.50");
        assert_eq!(
            tx.bank_account,
            "https://api.freeagent.com/v2/company/bank_accounts/123"
        );
        assert_eq!(tx.dated_on, "2024-01-15");
        assert_eq!(tx.description, Some("Amazon purchase".to_string()));
        assert_eq!(
            tx.full_description,
            Some("Debit of £25.50 from Amazon".to_string())
        );
        assert_eq!(tx.uploaded_at, Some("2024-01-16T10:30:00Z".to_string()));
        assert_eq!(tx.unexplained_amount, Some("-25.50".to_string()));
        assert!(!tx.is_manual);
        assert_eq!(tx.transaction_id, Some("tx_abc123".to_string()));
        assert_eq!(tx.created_at, Some("2024-01-16T10:30:00Z".to_string()));
        assert_eq!(tx.updated_at, Some("2024-01-16T10:30:00Z".to_string()));
        assert_eq!(tx.matching_transactions_count, 3);
    }

    #[test]
    fn test_bank_transaction_handles_optional_fields_as_null() {
        let json = r#"{
            "url": "https://api.freeagent.com/v2/company/bank_accounts/123/bank_transactions/789",
            "amount": "100.00",
            "bank_account": "https://api.freeagent.com/v2/company/bank_accounts/123",
            "dated_on": "2024-02-01",
            "description": null,
            "full_description": null,
            "uploaded_at": null,
            "unexplained_amount": null,
            "is_manual": true,
            "transaction_id": null,
            "created_at": null,
            "updated_at": null,
            "matching_transactions_count": 0
        }"#;

        let tx: BankTransaction = serde_json::from_str(json).expect("Failed to deserialize");
        assert_eq!(tx.description, None);
        assert_eq!(tx.full_description, None);
        assert_eq!(tx.uploaded_at, None);
        assert_eq!(tx.unexplained_amount, None);
        assert_eq!(tx.transaction_id, None);
        assert_eq!(tx.created_at, None);
        assert_eq!(tx.updated_at, None);
        assert!(tx.is_manual);
    }

    #[test]
    fn test_bank_transaction_serializes_back_to_json() {
        let tx = BankTransaction {
            url: "https://api.freeagent.com/v2/company/bank_accounts/123/bank_transactions/456"
                .to_string(),
            amount: "-25.50".to_string(),
            bank_account: "https://api.freeagent.com/v2/company/bank_accounts/123".to_string(),
            dated_on: "2024-01-15".to_string(),
            description: Some("Amazon purchase".to_string()),
            full_description: None,
            uploaded_at: None,
            unexplained_amount: None,
            is_manual: false,
            transaction_id: None,
            created_at: None,
            updated_at: None,
            matching_transactions_count: 3,
        };

        let json = serde_json::to_string(&tx).expect("Failed to serialize");
        let parsed: serde_json::Value = serde_json::from_str(&json).expect("Failed to parse");
        assert_eq!(parsed["url"], tx.url);
        assert_eq!(parsed["amount"], tx.amount);
        assert_eq!(parsed["is_manual"], false);
    }

    #[test]
    fn test_paginated_response_deserializes() {
        use super::{PaginatedResponse, BankTransaction};

        let json = r#"{
            "items": [
                {
                    "url": "https://api.freeagent.com/v2/company/bank_accounts/1/bank_transactions/10",
                    "amount": "-50.00",
                    "bank_account": "https://api.freeagent.com/v2/company/bank_accounts/1",
                    "dated_on": "2024-03-01",
                    "description": null,
                    "full_description": null,
                    "uploaded_at": null,
                    "unexplained_amount": null,
                    "is_manual": false,
                    "transaction_id": null,
                    "created_at": null,
                    "updated_at": null,
                    "matching_transactions_count": 0
                }
            ],
            "total_count": 42,
            "page_count": 5,
            "current_page": 1
        }"#;

        let resp: PaginatedResponse<BankTransaction> = serde_json::from_str(json).unwrap();
        assert_eq!(resp.total_count, 42);
        assert_eq!(resp.page_count, 5);
        assert_eq!(resp.current_page, 1);
        assert_eq!(resp.items.len(), 1);
    }

    #[test]
    fn test_bank_transactions_request_defaults() {
        use super::BankTransactionsRequest;
        let req = BankTransactionsRequest {
            page: None,
            per_page: None,
        };
        assert!(req.page.is_none());
        assert!(req.per_page.is_none());
    }

    #[test]
    fn test_bank_transaction_id_request() {
        use super::BankTransactionIdRequest;
        let req = BankTransactionIdRequest {
            id: "abc123".to_string(),
        };
        assert_eq!(req.id, "abc123");
    }

    #[test]
    fn test_bank_account_deserializes() {
        use super::BankAccount;

        let json = r#"{
            "url": "https://api.freeagent.com/v2/company/bank_accounts/99",
            "name": "Main Business Account",
            "account_number": "12345678",
            "currency": "GBP"
        }"#;

        let acct: BankAccount = serde_json::from_str(json).unwrap();
        assert_eq!(acct.name, "Main Business Account");
        assert_eq!(acct.account_number, Some("12345678".to_string()));
        assert_eq!(acct.currency, "GBP");
    }

    #[test]
    fn test_bank_account_handles_null_account_number() {
        use super::BankAccount;

        let json = r#"{
            "url": "https://api.freeagent.com/v2/company/bank_accounts/100",
            "name": "Savings",
            "account_number": null,
            "currency": "EUR"
        }"#;

        let acct: BankAccount = serde_json::from_str(json).unwrap();
        assert!(acct.account_number.is_none());
    }

    #[test]
    fn test_paginated_bank_accounts() {
        use super::{BankAccount, PaginatedResponse};

        let json = r#"{
            "items": [
                {
                    "url": "https://api.freeagent.com/v2/company/bank_accounts/1",
                    "name": "Checking",
                    "account_number": null,
                    "currency": "GBP"
                }
            ],
            "total_count": 1,
            "page_count": 1,
            "current_page": 1
        }"#;

        let resp: PaginatedResponse<BankAccount> = serde_json::from_str(json).unwrap();
        assert_eq!(resp.items.len(), 1);
        assert_eq!(resp.total_count, 1);
    }

    #[test]
    fn test_contact_deserializes() {
        use super::Contact;

        let json = r#"{
            "url": "https://api.freeagent.com/v2/company/contacts/7",
            "name": "Acme Corp",
            "is_business": true
        }"#;

        let contact: Contact = serde_json::from_str(json).unwrap();
        assert_eq!(contact.name, "Acme Corp");
        assert!(contact.is_business);
    }

    #[test]
    fn test_paginated_contacts() {
        use super::{Contact, PaginatedResponse};

        let json = r#"{
            "items": [
                {
                    "url": "https://api.freeagent.com/v2/company/contacts/1",
                    "name": "John Doe",
                    "is_business": false
                }
            ],
            "total_count": 5,
            "page_count": 2,
            "current_page": 1
        }"#;

        let resp: PaginatedResponse<Contact> = serde_json::from_str(json).unwrap();
        assert_eq!(resp.items.len(), 1);
        assert_eq!(resp.total_count, 5);
    }

    #[test]
    fn test_invoice_deserializes() {
        let json = r#"{
            "url": "https://api.freeagent.com/v2/company/invoices/10",
            "number": "INV-001",
            "contact_name": "Acme Corp",
            "is_credit_note": false,
            "status": "OPEN"
        }"#;

        let invoice: Invoice = serde_json::from_str(json).unwrap();
        assert_eq!(invoice.number, "INV-001");
        assert_eq!(invoice.contact_name, "Acme Corp");
        assert!(!invoice.is_credit_note);
        assert_eq!(invoice.status, "OPEN");
    }

    #[test]
    fn test_expense_deserializes() {
        let json = r#"{
            "url": "https://api.freeagent.com/v2/company/expenses/1",
            "user": "https://api.freeagent.com/v2/users/1",
            "category": "https://api.freeagent.com/v2/categories/5",
            "dated_on": "2024-06-15",
            "currency": "GBP",
            "gross_value": "45.00",
            "native_gross_value": "45.00",
            "sales_tax_rate": "20.0",
            "sales_tax_value": "7.50",
            "native_sales_tax_value": "7.50",
            "sales_tax_status": "TAXABLE",
            "ec_status": "UK",
            "description": "Office supplies",
            "receipt_reference": "REC-123"
        }"#;

        let expense: Expense = serde_json::from_str(json).unwrap();
        assert_eq!(expense.url, "https://api.freeagent.com/v2/company/expenses/1");
        assert_eq!(expense.dated_on, "2024-06-15");
        assert_eq!(expense.gross_value, Some("45.00".to_string()));
        assert_eq!(expense.sales_tax_status, Some("TAXABLE".to_string()));
        assert_eq!(expense.description, Some("Office supplies".to_string()));
    }

    #[test]
    fn test_expense_handles_optional_fields_as_null() {
        let json = r#"{
            "url": "https://api.freeagent.com/v2/company/expenses/2",
            "user": "https://api.freeagent.com/v2/users/1",
            "category": "Travel",
            "dated_on": "2024-07-01",
            "description": null
        }"#;

        let expense: Expense = serde_json::from_str(json).unwrap();
        assert_eq!(expense.gross_value, None);
        assert_eq!(expense.currency, None);
        assert_eq!(expense.description, None);
    }

    #[test]
    fn test_vat_return_deserializes() {
        let json = r#"{
            "url": "https://api.freeagent.com/v2/company/vat/returns/5",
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
        }"#;

        let vr: VatReturn = serde_json::from_str(json).unwrap();
        assert_eq!(vr.period_start, "2024-01-01");
        assert_eq!(vr.period_end, "2024-03-31");
        assert_eq!(vr.vat_return_period, "Q1 2024");
        assert_eq!(vr.status, "SUBMITTED");
        assert_eq!(vr.tax_due, Some("1250.00".to_string()));
    }

    #[test]
    fn test_vat_return_handles_null_fields() {
        let json = r#"{
            "url": "https://api.freeagent.com/v2/company/vat/returns/6",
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
        }"#;

        let vr: VatReturn = serde_json::from_str(json).unwrap();
        assert_eq!(vr.status, "DRAFT");
        assert!(vr.tax_due.is_none());
        assert!(vr.filing_deadline.is_none());
    }
}
