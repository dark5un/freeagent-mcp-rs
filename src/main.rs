use freeagent_mcp::client::FreeAgentClient;
use freeagent_mcp::models::{BankAccount, BankTransaction, Contact, Expense, Invoice, VatReturn};
use rmcp::{
    handler::server::wrapper::{Json, Parameters},
    schemars, serve_server, tool, tool_router,
};
use serde::{Deserialize, Serialize};

struct FreeAgentServer {
    client: FreeAgentClient,
}

#[derive(Debug, Deserialize, schemars::JsonSchema, Default)]
struct ListBankTransactionsParams {
    /// Page number (default: 1)
    page: Option<i64>,
    /// Number of items per page (optional)
    #[serde(rename = "per_page")]
    per_page: Option<i64>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct ListBankTransactionsOutput {
    transactions: Vec<BankTransaction>,
    total_count: i64,
    page_count: i64,
    current_page: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct GetBankTransactionParams {
    /// The bank transaction ID to fetch
    id: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct GetBankTransactionOutput {
    transaction: BankTransaction,
}

#[derive(Debug, Deserialize, schemars::JsonSchema, Default)]
struct ListBankAccountsParams {
    /// Page number (default: 1)
    page: Option<i64>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct ListBankAccountsOutput {
    accounts: Vec<BankAccount>,
    total_count: i64,
    page_count: i64,
    current_page: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema, Default)]
struct ListContactsParams {
    /// Page number (default: 1)
    page: Option<i64>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct ListContactsOutput {
    contacts: Vec<Contact>,
    total_count: i64,
    page_count: i64,
    current_page: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema, Default)]
struct ListInvoicesParams {
    /// Page number (default: 1)
    page: Option<i64>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct ListInvoicesOutput {
    invoices: Vec<Invoice>,
    total_count: i64,
    page_count: i64,
    current_page: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema, Default)]
struct GetContactParams {
    /// The contact ID to fetch
    id: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct GetContactOutput {
    contact: Contact,
}

#[derive(Debug, Deserialize, schemars::JsonSchema, Default)]
struct GetInvoiceParams {
    /// The invoice ID to fetch
    id: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct GetInvoiceOutput {
    invoice: Invoice,
}

#[derive(Debug, Deserialize, schemars::JsonSchema, Default)]
struct ListExpensesParams {
    /// Page number (default: 1)
    page: Option<i64>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct ListExpensesOutput {
    expenses: Vec<Expense>,
    total_count: i64,
    page_count: i64,
    current_page: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema, Default)]
struct GetExpenseParams {
    /// The expense ID to fetch
    id: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct GetExpenseOutput {
    expense: Expense,
}

#[derive(Debug, Deserialize, schemars::JsonSchema, Default)]
struct ListVatReturnsParams {
    /// Page number (default: 1)
    page: Option<i64>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct ListVatReturnsOutput {
    vat_returns: Vec<VatReturn>,
    total_count: i64,
    page_count: i64,
    current_page: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema, Default)]
struct GetVatReturnParams {
    /// The VAT return ID to fetch
    id: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct GetVatReturnOutput {
    vat_return: VatReturn,
}

#[tool_router(server_handler)]
impl FreeAgentServer {
    #[tool(
        name = "list_bank_transactions",
        description = "List bank transactions from FreeAgent with pagination"
    )]
    async fn list_bank_transactions(
        &self,
        params: Parameters<ListBankTransactionsParams>,
    ) -> Result<Json<ListBankTransactionsOutput>, String> {
        let page = params.0.page.unwrap_or(1);
        match self.client.fetch_bank_transactions(page, params.0.per_page).await {
            Ok(resp) => Ok(Json(ListBankTransactionsOutput {
                transactions: resp.items,
                total_count: resp.total_count,
                page_count: resp.page_count,
                current_page: resp.current_page,
            })),
            Err(e) => Err(format!("Failed to fetch bank transactions: {}", e)),
        }
    }

    #[tool(
        name = "get_bank_transaction",
        description = "Get a single bank transaction by ID from FreeAgent"
    )]
    async fn get_bank_transaction(
        &self,
        params: Parameters<GetBankTransactionParams>,
    ) -> Result<Json<GetBankTransactionOutput>, String> {
        match self.client.get_bank_transaction(&params.0.id).await {
            Ok(tx) => Ok(Json(GetBankTransactionOutput { transaction: tx })),
            Err(e) => Err(format!("Failed to fetch bank transaction: {}", e)),
        }
    }

    #[tool(
        name = "list_bank_accounts",
        description = "List bank accounts from FreeAgent with pagination"
    )]
    async fn list_bank_accounts(
        &self,
        params: Parameters<ListBankAccountsParams>,
    ) -> Result<Json<ListBankAccountsOutput>, String> {
        let page = params.0.page.unwrap_or(1);
        match self.client.fetch_bank_accounts(page).await {
            Ok(resp) => Ok(Json(ListBankAccountsOutput {
                accounts: resp.items,
                total_count: resp.total_count,
                page_count: resp.page_count,
                current_page: resp.current_page,
            })),
            Err(e) => Err(format!("Failed to fetch bank accounts: {}", e)),
        }
    }

    #[tool(
        name = "list_contacts",
        description = "List contacts (customers and suppliers) from FreeAgent with pagination"
    )]
    async fn list_contacts(
        &self,
        params: Parameters<ListContactsParams>,
    ) -> Result<Json<ListContactsOutput>, String> {
        let page = params.0.page.unwrap_or(1);
        match self.client.fetch_contacts(page).await {
            Ok(resp) => Ok(Json(ListContactsOutput {
                contacts: resp.items,
                total_count: resp.total_count,
                page_count: resp.page_count,
                current_page: resp.current_page,
            })),
            Err(e) => Err(format!("Failed to fetch contacts: {}", e)),
        }
    }

    #[tool(
        name = "get_contact",
        description = "Get a single contact by ID from FreeAgent"
    )]
    async fn get_contact(
        &self,
        params: Parameters<GetContactParams>,
    ) -> Result<Json<GetContactOutput>, String> {
        match self.client.get_contact(&params.0.id).await {
            Ok(contact) => Ok(Json(GetContactOutput { contact })),
            Err(e) => Err(format!("Failed to fetch contact: {}", e)),
        }
    }

    #[tool(
        name = "list_invoices",
        description = "List invoices from FreeAgent with pagination"
    )]
    async fn list_invoices(
        &self,
        params: Parameters<ListInvoicesParams>,
    ) -> Result<Json<ListInvoicesOutput>, String> {
        let page = params.0.page.unwrap_or(1);
        match self.client.fetch_invoices(page).await {
            Ok(resp) => Ok(Json(ListInvoicesOutput {
                invoices: resp.items,
                total_count: resp.total_count,
                page_count: resp.page_count,
                current_page: resp.current_page,
            })),
            Err(e) => Err(format!("Failed to fetch invoices: {}", e)),
        }
    }

    #[tool(
        name = "list_expenses",
        description = "List expenses from FreeAgent with pagination"
    )]
    async fn list_expenses(
        &self,
        params: Parameters<ListExpensesParams>,
    ) -> Result<Json<ListExpensesOutput>, String> {
        let page = params.0.page.unwrap_or(1);
        match self.client.fetch_expenses(page).await {
            Ok(resp) => Ok(Json(ListExpensesOutput {
                expenses: resp.items,
                total_count: resp.total_count,
                page_count: resp.page_count,
                current_page: resp.current_page,
            })),
            Err(e) => Err(format!("Failed to fetch expenses: {}", e)),
        }
    }

    #[tool(
        name = "get_expense",
        description = "Get a single expense by ID from FreeAgent"
    )]
    async fn get_expense(
        &self,
        params: Parameters<GetExpenseParams>,
    ) -> Result<Json<GetExpenseOutput>, String> {
        match self.client.get_expense(&params.0.id).await {
            Ok(exp) => Ok(Json(GetExpenseOutput { expense: exp })),
            Err(e) => Err(format!("Failed to fetch expense: {}", e)),
        }
    }

    #[tool(
        name = "get_invoice",
        description = "Get a single invoice by ID from FreeAgent"
    )]
    async fn get_invoice(
        &self,
        params: Parameters<GetInvoiceParams>,
    ) -> Result<Json<GetInvoiceOutput>, String> {
        match self.client.get_invoice(&params.0.id).await {
            Ok(inv) => Ok(Json(GetInvoiceOutput { invoice: inv })),
            Err(e) => Err(format!("Failed to fetch invoice: {}", e)),
        }
    }

    #[tool(
        name = "list_vat_returns",
        description = "List VAT returns from FreeAgent with pagination"
    )]
    async fn list_vat_returns(
        &self,
        params: Parameters<ListVatReturnsParams>,
    ) -> Result<Json<ListVatReturnsOutput>, String> {
        let page = params.0.page.unwrap_or(1);
        match self.client.fetch_vat_returns(page).await {
            Ok(resp) => Ok(Json(ListVatReturnsOutput {
                vat_returns: resp.items,
                total_count: resp.total_count,
                page_count: resp.page_count,
                current_page: resp.current_page,
            })),
            Err(e) => Err(format!("Failed to fetch VAT returns: {}", e)),
        }
    }

    #[tool(
        name = "get_vat_return",
        description = "Get a single VAT return by ID from FreeAgent"
    )]
    async fn get_vat_return(
        &self,
        params: Parameters<GetVatReturnParams>,
    ) -> Result<Json<GetVatReturnOutput>, String> {
        match self.client.get_vat_return(&params.0.id).await {
            Ok(vr) => Ok(Json(GetVatReturnOutput { vat_return: vr })),
            Err(e) => Err(format!("Failed to fetch VAT return: {}", e)),
        }
    }
}

fn main() {
    let base_url = std::env::var("FREEAGENT_API_URL").unwrap_or_else(|_| {
        "https://api.sandbox.freeagent.com/v2".to_string()
    });
    let token = std::env::var("FREEAGENT_ACCESS_TOKEN").ok();

    let client = match token {
        Some(t) => FreeAgentClient::with_token(&base_url, t),
        None => FreeAgentClient::new(&base_url),
    };

    let server = FreeAgentServer { client };
    let (stdin, stdout) = rmcp::transport::stdio();
    let router = rmcp::handler::server::router::Router::new(server);
    tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(serve_server(router, (stdin, stdout)))
        .ok();
}
