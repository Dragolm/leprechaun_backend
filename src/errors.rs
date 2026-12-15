use std::{error::Error, fmt};

#[derive(Debug)]
pub enum BudgetError {
    NotFound(i32),
    InvalidAmount,
    Unimplemented,
}

impl fmt::Display for BudgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BudgetError::NotFound(id) => write!(f, "budget {} not found", id),
            BudgetError::InvalidAmount => write!(f, "Not a valid number"),
            BudgetError::Unimplemented => {
                write!(f, "This feature or funtion is currently Unimplemented")
            }
        }
    }
}

#[derive(Debug)]
pub enum DBError {
    BudgetNotFound,
    ExpenseNotFound,
    Unimplemented,
    SomeError,
}

// TODO: Take some stringvalue from the function along with the error and print it. eg BudgetNotFoun(25) where 25 is the budget Id searched for
impl fmt::Display for DBError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DBError::SomeError => write!(f, "DB errored idk why"),
            DBError::Unimplemented => {
                write!(f, "This feature or funtion is currently Unimplemented")
            }
            DBError::BudgetNotFound => write!(f, "Could not find the budget"),
            DBError::ExpenseNotFound => write!(f, "Could not find the expenense"),
        }
    }
}
