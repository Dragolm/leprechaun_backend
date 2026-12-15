// use crate::errors::BudgetError;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_BUDGET_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_EXPENSE_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BudgetId {
    pub id: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExpenseId {
    pub id: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TagId {
    id: u64,
}

#[derive(Debug, Clone)]
pub struct Tag {
    id: TagId,
    name: String,
    description: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Budget {
    id: BudgetId,
    name: String,
    og_amount: u64,
    balance: u64,
    parents: Vec<BudgetId>,
    start_date: String, //Placeholder
    end_date: String,   //Placeholder
}

#[derive(Debug, Clone)]
pub struct Expense {
    id: ExpenseId,
    amount: u32,
    date: String, //Placeholder
    tags: Vec<Tag>,
}

impl Budget {
    fn new(
        name: String,
        amount: u64,
        parents: Vec<BudgetId>,
        start_date: String,
        end_date: String,
    ) -> Self {
        Budget {
            id: BudgetId {
                id: NEXT_BUDGET_ID.fetch_add(1, Ordering::Relaxed),
            },
            name,
            og_amount: amount,
            balance: amount,
            parents,
            start_date,
            end_date,
        }
    }

    pub fn get_id(&self) -> BudgetId {
        self.id
    }

    pub fn get_name(&self) -> String {
        self.name.clone()
    }
}

impl Expense {
    pub fn get_id(&self) -> ExpenseId {
        self.id
    }

    pub fn get_amount(&self) -> u32 {
        self.amount
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn check_constructor() {
        let constr_object = Budget::new(
            "bud".to_string(),
            25,
            Vec::new(),
            "start_date".to_string(),
            "end_date".to_string(),
        );
        assert_eq!(constr_object.name, "bud");
        assert_eq!(constr_object.og_amount, 25);
        assert_eq!(constr_object.balance, 25);
        assert_eq!(constr_object.parents, Vec::new());
        assert_eq!(constr_object.start_date, "start_date");
        assert_eq!(constr_object.end_date, "end_date");
    }
}
