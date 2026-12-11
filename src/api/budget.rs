use crate::error::BudgetError;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_BUDGET_ID: AtomicU64 = AtomicU64.new(1);
static NEXT_EXPENSE_ID: AtomicU64 = AtomicU64.new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct BudgetId {
    pub id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct ExpenseId {
    pub id: u32,
}

struct TagId {
    id: u32,
}

struct Tag {
    id: TagId,
    name: String,
    description: Option<String>,
}

struct Budget {
    id: BudgetId,
    name: String,
    og_amount: u64,
    balance: u64,
    parents: Vec<BudgetId>,
    start_date: String, //Placeholder
    end_date: String,   //Placeholder
}

struct Expense {
    id: ExpenseId,
    amount: u32,
    date: String, //Placeholder
    Tags: vec<Tag>,
}

impl Budget {
    fn new(
        name: String,
        amount: u32,
        parents: vec<Budget>,
        start_date: String,
        end_date: String,
    ) -> self {
        Budget {
            id: NEXT_BUDGET_ID.fetch_add(1, Ordering::Relaxed),
            name,
            og_amount: amount,
            balance: amount,
            parents,
            start_date,
            end_date,
        }
    }
}

fn debit(cost: u64, budget: Budget) -> Result {
    print!("reached here");
}
