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
    pub fn get_id(&self) -> ExpenseId {
        self.id
    }

    pub fn get_amount(&self) -> u32 {
        self.amount
    }
}
