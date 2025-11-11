#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to store employee payroll information
#[contracttype]
#[derive(Clone)]
pub struct Employee {
    pub emp_id: u64,
    pub name: String,
    pub salary_amount: i128,
    pub currency: String,  // e.g., "USDC", "XLM", "EUR"
    pub is_active: bool,
    pub last_paid: u64,
}

// Structure to track overall payroll statistics
#[contracttype]
#[derive(Clone)]
pub struct PayrollStats {
    pub total_employees: u64,
    pub active_employees: u64,
    pub total_disbursed: i128,
    pub last_disbursement: u64,
}

// For referencing the PayrollStats
const PAYROLL_STATS: Symbol = symbol_short!("P_STATS");

// Mapping employee_id to Employee struct
#[contracttype]
pub enum EmployeeBook {
    Employee(u64)
}

// Counter for generating unique employee IDs
const EMPLOYEE_COUNT: Symbol = symbol_short!("EMP_CNT");

#[contract]
pub struct PayrollContract;

#[contractimpl]
impl PayrollContract {
    
    // Function 1: Add a new employee to the payroll system
    pub fn add_employee(
        env: Env, 
        name: String, 
        salary_amount: i128, 
        currency: String
    ) -> u64 {
        // Get current employee count and increment
        let mut emp_count: u64 = env.storage().instance().get(&EMPLOYEE_COUNT).unwrap_or(0);
        emp_count += 1;
        
        // Get current timestamp
        let time = env.ledger().timestamp();
        
        // Create new employee record
        let new_employee = Employee {
            emp_id: emp_count,
            name: name.clone(),
            salary_amount,
            currency: currency.clone(),
            is_active: true,
            last_paid: 0,  // Not paid yet
        };
        
        // Update payroll statistics
        let mut stats = Self::get_payroll_stats(env.clone());
        stats.total_employees += 1;
        stats.active_employees += 1;
        
        // Store employee data
        env.storage().instance().set(&EmployeeBook::Employee(emp_count), &new_employee);
        env.storage().instance().set(&EMPLOYEE_COUNT, &emp_count);
        env.storage().instance().set(&PAYROLL_STATS, &stats);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Employee Added: ID {}, Name: {}", emp_count, name);
        emp_count
    }
    
    // Function 2: Disburse salary to an employee
    pub fn disburse_salary(env: Env, emp_id: u64) {
        // Retrieve employee record
        let mut employee = Self::get_employee_info(env.clone(), emp_id);
        
        // Verify employee exists and is active
        if employee.emp_id == 0 {
            log!(&env, "Employee ID {} not found", emp_id);
            panic!("Employee not found");
        }
        
        if !employee.is_active {
            log!(&env, "Employee ID {} is not active", emp_id);
            panic!("Employee is not active");
        }
        
        // Get current timestamp
        let time = env.ledger().timestamp();
        
        // Update employee's last paid timestamp
        employee.last_paid = time;
        
        // Update payroll statistics
        let mut stats = Self::get_payroll_stats(env.clone());
        stats.total_disbursed += employee.salary_amount;
        stats.last_disbursement = time;
        
        // Store updated data
        env.storage().instance().set(&EmployeeBook::Employee(emp_id), &employee);
        env.storage().instance().set(&PAYROLL_STATS, &stats);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Salary disbursed to Employee ID {}: {} {}", 
             emp_id, employee.salary_amount, employee.currency);
    }
    
    // Function 3: Deactivate an employee (e.g., resignation, termination)
    pub fn deactivate_employee(env: Env, emp_id: u64) {
        // Retrieve employee record
        let mut employee = Self::get_employee_info(env.clone(), emp_id);
        
        // Verify employee exists
        if employee.emp_id == 0 {
            log!(&env, "Employee ID {} not found", emp_id);
            panic!("Employee not found");
        }
        
        // Check if already inactive
        if !employee.is_active {
            log!(&env, "Employee ID {} is already inactive", emp_id);
            panic!("Employee already inactive");
        }
        
        // Deactivate employee
        employee.is_active = false;
        
        // Update payroll statistics
        let mut stats = Self::get_payroll_stats(env.clone());
        stats.active_employees -= 1;
        
        // Store updated data
        env.storage().instance().set(&EmployeeBook::Employee(emp_id), &employee);
        env.storage().instance().set(&PAYROLL_STATS, &stats);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Employee ID {} deactivated", emp_id);
    }
    
    // Function 4: View employee information
    pub fn get_employee_info(env: Env, emp_id: u64) -> Employee {
        let key = EmployeeBook::Employee(emp_id);
        
        env.storage().instance().get(&key).unwrap_or(Employee {
            emp_id: 0,
            name: String::from_str(&env, "Not_Found"),
            salary_amount: 0,
            currency: String::from_str(&env, "N/A"),
            is_active: false,
            last_paid: 0,
        })
    }
    
    // View overall payroll statistics
    pub fn get_payroll_stats(env: Env) -> PayrollStats {
        env.storage().instance().get(&PAYROLL_STATS).unwrap_or(PayrollStats {
            total_employees: 0,
            active_employees: 0,
            total_disbursed: 0,
            last_disbursement: 0,
        })
    }
}