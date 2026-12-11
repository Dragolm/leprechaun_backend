use crate::api::budget::{Budget, BudgetId, Expense, ExpenseId};
use crate::error::DBError;

pub trait DBService {
    fn create_budget(&self, budget: Budget) -> Result<(), DBError>;
    fn delete_budget(&self, budget_id: BudgetId) -> Result<(), DBError>;
    fn update_budget(&self, budget: Budget) -> Result<(), DBError>;
    fn fetch_budget(&self, budget_id: BudgetId) -> Result<Budget, DBError>;
    fn get_budget_list(&self) -> Result<Vec<(BudgetId, String)>, DBError>;
    fn modify_budget(&self) -> Result<(), DBError> {
        DBError("feature not implemented")
    }
    fn record_expense(&self) -> Result<(), DBError>;
    fn get_expenses(&self, expense_id: ExpenseId) -> Result<Expense, DBError>;
    fn get_expense_list(&self) -> Result<Vec<(ExpenseId, String)>, DBError>;
}
