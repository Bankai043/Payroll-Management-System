# Payroll Management System

## Project Title
**Payroll Management System on Stellar Blockchain**

## Project Description
The Payroll Management System is a decentralized smart contract solution built on the Stellar blockchain using Soroban SDK. This automated payroll system enables organizations to manage employee records and distribute salaries in multiple currencies efficiently and transparently. The contract provides a secure, immutable, and auditable way to handle payroll operations, eliminating the need for traditional centralized payroll systems.

The system supports multi-currency salary disbursements, employee lifecycle management, and comprehensive payroll statistics tracking, all leveraging the speed and low transaction costs of the Stellar network.

## Project Vision
Our vision is to revolutionize payroll management by:

- **Democratizing Financial Services**: Making payroll systems accessible to organizations of all sizes, especially in regions with limited banking infrastructure
- **Ensuring Transparency**: Providing an immutable record of all salary disbursements on the blockchain
- **Reducing Costs**: Eliminating intermediaries and reducing transaction fees through Stellar's efficient network
- **Enabling Global Payments**: Supporting multi-currency payroll for international teams without traditional banking barriers
- **Automating Compliance**: Creating a trustless system that ensures accurate and timely salary disbursements

We envision a future where employees worldwide receive their salaries instantly, transparently, and in their preferred currency, regardless of geographical boundaries or banking limitations.

## Key Features

### 1. **Employee Management**
- Add new employees to the payroll system with unique IDs
- Store comprehensive employee information including name, salary amount, and preferred currency
- Track employee status (active/inactive)
- Maintain historical records of all employees

### 2. **Multi-Currency Support**
- Support for multiple currencies (USDC, XLM, EUR, and other Stellar-based assets)
- Each employee can receive salary in their preferred currency
- Flexible currency configuration per employee

### 3. **Automated Salary Disbursement**
- Streamlined salary payment function
- Timestamp tracking for each payment
- Automatic validation of employee status before disbursement
- Transaction logging for audit trails

### 4. **Employee Lifecycle Management**
- Employee activation/deactivation functionality
- Proper handling of employee exits (resignation, termination)
- Maintains data integrity throughout employee lifecycle

### 5. **Comprehensive Statistics**
- Track total number of employees (historical and active)
- Monitor total salary disbursed across all currencies
- Record last disbursement timestamp
- Real-time payroll analytics

### 6. **Security & Transparency**
- Immutable record of all payroll transactions
- Blockchain-based verification
- Transparent salary history
- Secure employee data storage

## Future Scope

### Short-term Enhancements
1. **Advanced Access Control**
   - Implement role-based permissions (Admin, HR, Finance)
   - Multi-signature approval for large disbursements
   - Employee self-service portal for viewing payment history

2. **Recurring Payments**
   - Automated monthly/bi-weekly salary schedules
   - Smart contract-based payment triggers
   - Batch processing for multiple employees

3. **Tax & Compliance**
   - Automatic tax deduction calculations
   - Integration with local tax regulations
   - Generate tax documents and certificates

### Medium-term Goals
4. **Enhanced Reporting**
   - Detailed financial reports and analytics
   - Export functionality for accounting systems
   - Visual dashboards for payroll insights

5. **Payment Flexibility**
   - Support for bonuses and variable compensation
   - Overtime and allowance management
   - Deduction handling (loans, advances)

6. **Integration Capabilities**
   - API for HRIS (Human Resource Information Systems)
   - Connection with time-tracking systems
   - Integration with accounting software (QuickBooks, Xero)

### Long-term Vision
7. **Cross-Chain Compatibility**
   - Bridge to other blockchain networks
   - Support for additional cryptocurrencies
   - Interoperability with DeFi protocols

8. **AI-Powered Features**
   - Predictive payroll analytics
   - Fraud detection mechanisms
   - Salary benchmarking and recommendations

9. **Decentralized Governance**
   - DAO structure for payroll policy decisions
   - Community-driven feature development
   - Voting mechanisms for system upgrades

10. **Advanced Financial Services**
    - Salary-backed loans and advances
    - Savings and investment options
    - Insurance integration
    - Retirement planning tools

---

## Technical Specifications

**Blockchain**: Stellar Network  
**Smart Contract Framework**: Soroban SDK  
**Language**: Rust  
**Storage**: Instance storage with TTL management  
**Supported Currencies**: XLM, USDC, and other Stellar assets

## Getting Started

### Prerequisites
- Rust toolchain
- Soroban CLI
- Stellar testnet/mainnet account

### Installation
```bash
# Clone the repository
git clone <repository-url>

# Build the contract
cargo build --target wasm32-unknown-unknown --release

# Deploy to Stellar network
soroban contract deploy --wasm target/wasm32-unknown-unknown/release/payroll_contract.wasm
```

### Usage Examples

**Add an Employee:**
```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  -- add_employee \
  --name "John Doe" \
  --salary_amount 5000000000 \
  --currency "USDC"
```

**Disburse Salary:**
```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  -- disburse_salary \
  --emp_id 1
```

**View Employee Info:**
```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  -- get_employee_info \
  --emp_id 1
```

**Deactivate Employee:**
```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  -- deactivate_employee \
  --emp_id 1
```

**View Payroll Statistics:**
```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  -- get_payroll_stats
```

## Smart Contract Functions

### Core Functions

1. **`add_employee(name: String, salary_amount: i128, currency: String) -> u64`**
   - Adds a new employee to the payroll system
   - Returns the unique employee ID
   - Automatically activates the employee

2. **`disburse_salary(emp_id: u64)`**
   - Processes salary payment for a specific employee
   - Updates payment timestamp
   - Validates employee status before disbursement

3. **`deactivate_employee(emp_id: u64)`**
   - Deactivates an employee (for resignations/terminations)
   - Maintains historical records
   - Updates active employee count

4. **`get_employee_info(emp_id: u64) -> Employee`**
   - Retrieves complete employee information
   - Returns employee details including payment history

5. **`get_payroll_stats() -> PayrollStats`**
   - Returns overall payroll statistics
   - Includes total employees, active count, and total disbursed amount

## Data Structures

### Employee
```rust
pub struct Employee {
    pub emp_id: u64,           // Unique employee identifier
    pub name: String,          // Employee name
    pub salary_amount: i128,   // Salary amount in stroops
    pub currency: String,      // Currency code (e.g., "USDC", "XLM")
    pub is_active: bool,       // Employment status
    pub last_paid: u64,        // Last payment timestamp
}
```

### PayrollStats
```rust
pub struct PayrollStats {
    pub total_employees: u64,    // Total number of employees ever added
    pub active_employees: u64,   // Currently active employees
    pub total_disbursed: i128,   // Total amount disbursed (all currencies)
    pub last_disbursement: u64,  // Timestamp of last payment
}


## Contract Details
CA7NJADHSLYOHSUI3B3FQY3HTHWFF2TFGLELXZ5T6R7N7ODG6UBVG3PW
![alt text](image.png)