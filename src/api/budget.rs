use crate::error::BudgetError;

enum BudgetId {
    id(u32),
}

struct Budget {
    id: BudgetId,
    balance: u64,
    parents: Vec<BudgetId>,
}

fn debit(cost: u64, budget: Budget) -> Result {
    print!("reached here");
}
