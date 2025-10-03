
use ink::prelude::string::String;

#[derive(Debug, PartialEq, Eq, Clone)]
#[ink::scale_derive(Encode, Decode, TypeInfo)]

pub enum PSP22Error {
    Custom(String),
    InsufficientBalance,
    InsufficientAllowance,
    PermitExpired,
    PermitInvalid,
}