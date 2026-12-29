mod account;
mod server;
mod strategies;

pub use account::Account;
pub use server::{Answer, MadeUpServer};
pub use strategies::{
    WORKSPACE_COUNT, any_people, identity_number, key_number, place_people,
    workspace_number,
};
