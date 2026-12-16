use crate::api::budget::{Budget, BudgetId};
use crate::api::expense::{Expense, ExpenseId};
use crate::api::tag::{Tag, TagId};
use crate::db::db_service::{BudgetDBService, ExpenseDBService, TagDBService};
use crate::errors::DBError;
use std::collections::HashMap;
use std::sync::Mutex;

struct InMemoryDB {
    budgets: Mutex<HashMap<BudgetId, Budget>>,
    expenses: Mutex<HashMap<ExpenseId, Expense>>,
    tags: Mutex<HashMap<TagId, Tag>>,
}

impl InMemoryDB {
    fn new() -> Self {
        InMemoryDB {
            budgets: Mutex::new(HashMap::new()),
            expenses: Mutex::new(HashMap::new()),
            tags: Mutex::new(HashMap::new()),
        }
    }
}

impl BudgetDBService for InMemoryDB {
    fn create_budget(&self, budget: Budget) -> Result<(), DBError> {
        {
            let mut budget_guard = self.budgets.lock().unwrap();
            budget_guard.insert(budget.get_id(), budget);
        }
        Ok(())
    }

    fn delete_budget(&self, budget_id: BudgetId) -> Result<(), DBError> {
        {
            let mut budget_guard = self.budgets.lock().unwrap();
            budget_guard.remove(&budget_id);
        }
        Ok(())
    }

    fn update_budget(&self, budget_id: BudgetId, balance: u64) -> Result<(), DBError> {
        {
            let mut budget_guard = self.budgets.lock().unwrap();
            match budget_guard.get_mut(&budget_id) {
                Some(budget) => budget.update_balance(balance),
                None => return Err(DBError::SomeError),
            };
        }
        Ok(())
    }

    fn fetch_budget(&self, budget_id: BudgetId) -> Result<Budget, DBError> {
        {
            let budget_guard = self.budgets.lock().unwrap();
            budget_guard
                .get(&budget_id)
                .cloned()
                .ok_or(DBError::BudgetNotFound)
        }
    }

    fn get_budget_list(&self) -> Result<Vec<(BudgetId, String)>, DBError> {
        let mut budget_list: Vec<(BudgetId, String)> = Vec::new();
        {
            let budget_guard = self.budgets.lock().unwrap();
            for budget in budget_guard.values() {
                budget_list.push((budget.get_id(), budget.get_name()));
            }
        }
        Ok(budget_list)
    }
}

impl ExpenseDBService for InMemoryDB {
    fn record_expense(&self, expense: Expense) -> Result<(), DBError> {
        {
            let mut expense_guard = self.expenses.lock().unwrap();
            expense_guard.insert(expense.get_id(), expense);
        }
        Ok(())
    }

    fn get_expense(&self, expense_id: ExpenseId) -> Result<Expense, DBError> {
        {
            let expense_guard = self.expenses.lock().unwrap();
            match expense_guard.get(&expense_id) {
                Some(expense) => Ok(expense.clone()),
                None => Err(DBError::ExpenseNotFound),
            }
        }
    }

    fn get_expense_list(&self) -> Result<Vec<(ExpenseId, u32)>, DBError> {
        let mut expense_list: Vec<(ExpenseId, u32)> = Vec::new();
        {
            let expense_guard = self.expenses.lock().unwrap();
            for expense in expense_guard.values() {
                expense_list.push((expense.get_id(), expense.get_amount()));
            }
        }
        Ok(expense_list)
    }
}

impl TagDBService for InMemoryDB {
    fn create_tag(&self, tag: Tag) -> Result<(), DBError> {
        {
            let mut tag_guard = self.tags.lock().unwrap();
            tag_guard.insert(tag.get_id(), tag);
        }
        Ok(())
    }

    fn update_tag(&self, name: String, tag_id: TagId) -> Result<(), DBError> {
        {
            let mut tag_guard = self.tags.lock().unwrap();
            let tag = match tag_guard.get_mut(&tag_id) {
                Some(tag) => tag,
                None => return Err(DBError::SomeError),
            };
            tag.set_name(name);
        }
        Ok(())
    }

    fn delete_tag(&self, tag_id: TagId) -> Result<(), DBError> {
        {
            let mut tag_guard = self.tags.lock().unwrap();
            tag_guard.remove(&tag_id);
        }
        Ok(())
    }
}
