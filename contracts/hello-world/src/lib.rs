#![no_std]

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env};

#[contracttype]
#[derive(Clone)]
pub struct AccountData {
    pub points: i128,
    pub updated_at: u64,
}

#[contracttype]
pub enum DataKey {
    Admin,
    Account(Address),
    TotalIssued,
}

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    InvalidPoints = 4,
    InsufficientPoints = 5,
    ArithmeticOverflow = 6,
}

#[contract]
pub struct CafePoints;

#[contractimpl]
impl CafePoints {
    // Khởi tạo contract với địa chỉ chủ quán đúng một lần.
    pub fn init(env: Env, admin: Address) -> Result<(), Error> {
        admin.require_auth();

        let storage = env.storage().persistent();
        if storage.has(&DataKey::Admin) {
            return Err(Error::AlreadyInitialized);
        }

        storage.set(&DataKey::Admin, &admin);
        storage.set(&DataKey::TotalIssued, &0_i128);
        Ok(())
    }

    // Chủ quán cộng điểm cho khách.
    pub fn add_points(
        env: Env,
        admin: Address,
        customer: Address,
        points: i128,
    ) -> Result<(), Error> {
        admin.require_auth();

        let storage = env.storage().persistent();
        let stored_admin: Address = storage
            .get(&DataKey::Admin)
            .ok_or(Error::NotInitialized)?;
        if admin != stored_admin {
            return Err(Error::Unauthorized);
        }
        if points <= 0 {
            return Err(Error::InvalidPoints);
        }

        let account_key = DataKey::Account(customer);
        let mut account: AccountData = storage.get(&account_key).unwrap_or(AccountData {
            points: 0,
            updated_at: 0,
        });
        let total: i128 = storage.get(&DataKey::TotalIssued).unwrap_or(0);

        account.points = account
            .points
            .checked_add(points)
            .ok_or(Error::ArithmeticOverflow)?;
        let new_total = total
            .checked_add(points)
            .ok_or(Error::ArithmeticOverflow)?;
        account.updated_at = env.ledger().timestamp();

        storage.set(&account_key, &account);
        storage.set(&DataKey::TotalIssued, &new_total);
        Ok(())
    }

    // Khách đổi điểm từ tài khoản của chính mình.
    pub fn redeem(env: Env, customer: Address, points: i128) -> Result<(), Error> {
        customer.require_auth();

        let storage = env.storage().persistent();
        if !storage.has(&DataKey::Admin) {
            return Err(Error::NotInitialized);
        }
        if points <= 0 {
            return Err(Error::InvalidPoints);
        }

        let account_key = DataKey::Account(customer);
        let mut account: AccountData = storage.get(&account_key).unwrap_or(AccountData {
            points: 0,
            updated_at: 0,
        });
        if points > account.points {
            return Err(Error::InsufficientPoints);
        }

        account.points -= points;
        account.updated_at = env.ledger().timestamp();
        storage.set(&account_key, &account);
        Ok(())
    }

    // Xem số điểm hiện có của một khách.
    pub fn get_points(env: Env, customer: Address) -> Result<i128, Error> {
        let storage = env.storage().persistent();
        if !storage.has(&DataKey::Admin) {
            return Err(Error::NotInitialized);
        }

        let account: AccountData = storage
            .get(&DataKey::Account(customer))
            .unwrap_or(AccountData {
                points: 0,
                updated_at: 0,
            });
        Ok(account.points)
    }

    // Xem tổng số điểm đã phát ra.
    pub fn get_total_issued(env: Env) -> Result<i128, Error> {
        let storage = env.storage().persistent();
        if !storage.has(&DataKey::Admin) {
            return Err(Error::NotInitialized);
        }

        Ok(storage.get(&DataKey::TotalIssued).unwrap_or(0))
    }
}
