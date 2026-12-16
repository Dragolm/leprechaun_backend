use crate::api::budget::BudgetId;
use crate::api::tag::TagId;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_EXPENSE_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExpenseId {
    pub id: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expense {
    id: ExpenseId,
    budget_id: BudgetId,
    amount: u32,
    date: String, //Placeholder
    tags: Vec<TagId>,
}

impl Expense {
    fn new(
        //UNITTESTED
        budget_id: BudgetId,
        amount: u32,
        date: String,
        tags: Vec<TagId>,
    ) -> Self {
        Expense {
            id: ExpenseId {
                id: NEXT_EXPENSE_ID.fetch_add(1, Ordering::Relaxed),
            },
            budget_id,
            amount,
            date,
            tags,
        }
    }

    pub fn get_id(&self) -> ExpenseId {
        self.id
    }

    pub fn get_amount(&self) -> u32 {
        //UNITTESTED
        self.amount
    }

    pub fn get_budget_id(&self) -> BudgetId {
        //UNITTESTED
        self.budget_id.clone()
    }

    pub fn set_amount(&mut self, amount: u32) {
        //UNITTESTED
        self.amount = amount;
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn check_budget_constructor() {
        let bid = BudgetId { id: 2 };
        let expense = Expense::new(bid, 20, "date".to_string(), Vec::new());
        assert_eq!(expense.budget_id, BudgetId { id: 2 });
        assert_eq!(expense.amount, 20);
        assert_eq!(expense.date, "date");
        assert_eq!(expense.tags, Vec::new());
    }

    #[test]
    fn check_budget_getter_functions() {
        let bid = BudgetId { id: 2 };
        let expense = Expense::new(bid, 20, "date".to_string(), Vec::new());
        assert_eq!(expense.get_amount(), 20);
        assert_eq!(expense.get_budget_id(), bid);
    }

    #[test]
    fn check_budget_setter_functions() {
        let bid = BudgetId { id: 2 };
        let mut expense = Expense::new(bid, 20, "date".to_string(), Vec::new());
        expense.set_amount(50);
        assert_eq!(expense.amount, 50)
    }
}
