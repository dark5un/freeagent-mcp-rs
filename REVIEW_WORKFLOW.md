# FreeAgent MCP Project Structure
/location: /var/home/panos/Distros/Hermes/projects/github.com/dark5un/freeagent-mcp-rs

# Automated Review Workflow Configuration  
# This project will be auto-reviewed when changes are made

## When a reviewer recommends changes:
1. Apply fix to code files (Cargo.toml, src/main.rs, etc.)
2. The system detects file change timestamp
3. AUTOMATICALLY trigger hermes-verify cycle:
   - cargo check -- verify compilation with LSP analysis
   - cargo test --verify contract tests still pass  
   - clippy --check for new quality issues

## Review Log Structure:
- Last review: 2024 (initial setup)
- Review method: rust-analyzer + clippy via mcpls MCP bridge  
- Contract tests: bank_transaction format verification

## Files to Monitor for Changes:
- src/main.rs (primary implementation)  
- Cargo.toml (dependencies)
- Any .rs files in src/

## Auto-review Trigger Conditions:
✅ File modification detected > 5 seconds ago
✅ Previous verification passed successfully  

Ready for automatic review on next change.