//! Signing in to a remote: the login a caller offers, answering libgit2's
//! requests for credentials, and why signing in gave up.

pub(crate) mod agent;
mod credentials_needed;
mod login;
mod sign_in;

pub use crate::credentials::{credentials_needed::CredentialsNeeded, login::Login};

pub(crate) use crate::credentials::sign_in::SignIn;
