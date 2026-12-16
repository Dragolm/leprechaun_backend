use crate::api::budget::{Budget, BudgetId};
use crate::api::expense::{Expense, ExpenseId};
use crate::api::tag::{Tag, TagId};
use crate::errors::DBError;

pub trait BudgetDBService {
    fn create_budget(&self, budget: Budget) -> Result<(), DBError>;
    fn delete_budget(&self, budget_id: BudgetId) -> Result<(), DBError>;
    fn update_budget(&self, budget_id: BudgetId, balance: u64) -> Result<(), DBError>;
    fn fetch_budget(&self, budget_id: BudgetId) -> Result<Budget, DBError>;
    fn get_budget_list(&self) -> Result<Vec<(BudgetId, String)>, DBError>;
    fn modify_budget(&self) -> Result<(), DBError> {
        Err(DBError::Unimplemented)
    }
}

pub trait ExpenseDBService {
    fn record_expense(&self, expense: Expense) -> Result<(), DBError>;
    fn get_expense(&self, expense_id: ExpenseId) -> Result<Expense, DBError>;
    fn get_expense_list(&self) -> Result<Vec<(ExpenseId, u32)>, DBError>;
}

pub trait TagDBService {
    fn create_tag(&self, tag: Tag) -> Result<(), DBError>;
    fn update_tag(&self, name: String, tag_id: TagId) -> Result<(), DBError>;
    fn delete_tag(&self, tag_id: TagId) -> Result<(), DBError>;
}
