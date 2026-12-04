//! Getting a login to the server: sending a request again with a login
//! the user types when the server says a remote needs one, and explaining
//! an SSH sign-in that no login can fix.

mod attempt;
mod login_prompt;
mod sign_in_problem;
mod with_logins;

pub(crate) use crate::sign_in::{
    attempt::Attempt, sign_in_problem::SignInProblem, with_logins::with_logins,
};
