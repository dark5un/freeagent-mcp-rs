# freeagent-mcp-rs - Proof of Concept Test Goals

## TDD Approach for FreeAgent MCP Server in Rust

### Feature List (Will be implemented one at a time):
1. `[TEST]` Server starts successfully and communicates over stdio
2. `[TEST]` `list_bank_transactions` tool returns valid JSON response structure  
3. `[TEST]` Tool registration with correct schema works
4. `[IMPLEMENT]` Real FreeAgent API calls (requires OAuth token)

## Test Plan

### Unit Tests to Add:
- test_bank_transaction_serialization() - Verify BankTransaction struct can serialize/deserialize JSON like FreeAgent returns
- test_list_transactions_response() - Verify response format  
- test_tool_call_returns_valid_result() - Verify MCP tool call result structure

### Integration Tests:
- Start server with stdin/stdout, send MCP initialize request, verify response

## Current Status: READY FOR TDD IMPLEMENTATION