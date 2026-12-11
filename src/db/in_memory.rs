use crate::api::budget::{Budget, BudgetId, Expense, ExpenseId};
use crate::db::db_service::DBService;
use std::collections::HashMap;
use std::sync::Mutex;

struct InMemoryDB {
    budgets: Mutex<HashMap<BudgetId, Budget>>,
    expenses: Mutex<HashMap<ExpenseId, Expense>>,
}

impl InMemoryDB {
    fn new() -> self {
        InMemoryDB {
            budgets: Mutex::new(HashMap::new()),
            expenses: Mutex::new(HashMap::new()),
        }
    }
}

impl DBService for InMemoryDB {
    fn create_budget(&self, budget: Budget) -> Result<(), DBError> {
        {
            let mut budget_guard = self.budgets.lock().unwrap();
            budget_guard.insert(Budget.id, Budget);
        }
        Ok(())
    }

    fn delete_budget(&self, budget_id: BudgetId) -> Result<(), DBError> {
        {
            let mut budget_guard = self.budgets.lock().unwrap();
            budget_guard.remove(budget_id);
        }
        Ok(())
    }

    fn update_budget(&self, budget: Budget) -> Result<(), DBError> {
        {
            let mut budget_guard = self.budgets.lock().unwrap();
            budget_guard.insert(budget.id, budget);
        }
        Ok(())
    }

    fn fetch_budget(&self, budget_id: BudgetId) -> Result<Budget, DBError> {
        {
            let budget_guard = self.budgets.lock().unwrap();
            match budget_guard.get(budget_id) {
                Some(budget) => budget,
                None => return DBError::BudgetNotFound,
            }
        }
    }

    fn get_budget_list(&self) -> Result<Vec<(BudgetId, String)>, DBError> {
        let mut budget_list: Vec<(BudgetId, String)> = vec::new();
        {
            let budget_guard = self.budgets.lock().unwrap();
            for budget in budget_guard.values {
                budget_list.push((budget.id, budget.name));
            }
        }
        budget_list
    }

    fn record_expense(&self, expense: Expense) -> Result<(), DBError> {
        {
            let mut expense_guard = self.expenses.lock().unwrap();
            expense_guard.insert(expense.id, expense)
        }
        Ok(())
    }

    fn get_expenses(&self, expense_id: ExpenseId) -> Result<Expense, DBError> {
        {
            let expense_guard = self.expenses.lock().unwrap();
            match expense_guard.get(expense_id) {
                Some(expense) => expense,
                None => DBError::ExpenseNotFound,
            }
        }
    }

    fn get_expense_list(&self) -> Result<Vec<(ExpenseId, String)>, DBError> {
        let mut expense_list: Vec<(ExpenseId, String)> = vec::new();
        {
            let expense_guard = self.expenses.lock().unwrap();
            for expense in expense_guard.values {
                expense_list.push((expense.id, expense.name));
            }
        }
        expense_list
    }
}
