mod account;
mod saved_book;
mod server;
mod strategies;

pub use account::{Account, MadeUpSkill};
pub use saved_book::rewrite_book;
pub use server::{Answer, MadeUpServer, SERVER_ADDRESS};
pub use strategies::{
    Person, WORKSPACE_COUNT, any_people, identity_number, key_number,
    place_people, workspace_number,
};
