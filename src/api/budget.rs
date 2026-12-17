// use crate::errors::BudgetError;
// use jiff::civil::Date;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_BUDGET_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BudgetId {
    pub id: u64,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Budget {
    id: BudgetId,
    name: String,
    og_amount: u64,
    balance: u64,
    parents: Vec<BudgetId>,
    start_date: String, //Placeholder
    end_date: String,   //Placeholder
}

impl Budget {
    fn new(
        //UNITTESTED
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
        //UNITTESTED
        self.name.clone()
    }

    pub fn update_balance(&mut self, balance: u64) {
        //UNITTESTED
        self.balance = balance;
    }

    fn update(&mut self, name: String, credit_amount: u64) {
        //UNITTESTED
        self.name = name;
        self.og_amount = credit_amount;
    }
}

impl Budget {
    fn debit(&self, amount: u64) -> u64 {
        self.balance - amount
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn check_budget_constructor() {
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

    #[test]
    fn check_budget_getter_functions() {
        let budget = Budget::new(
            "bud".to_string(),
            25,
            Vec::new(),
            "start_date".to_string(),
            "end_date".to_string(),
        );
        assert_eq!(budget.get_name(), "bud")
    }

    #[test]
    fn check_budget_setter_functions() {
        let mut budget = Budget::new(
            "bud".to_string(),
            25,
            Vec::new(),
            "start_date".to_string(),
            "end_date".to_string(),
        );

        budget.update_balance(50);
        assert_eq!(budget.balance, 50);

        budget.update("bud2".to_string(), 50);
        assert_eq!(budget.og_amount, 50);
        assert_eq!(budget.name, "bud2")
    }
}
