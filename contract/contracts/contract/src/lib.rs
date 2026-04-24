#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol, String, Address, Map};

#[contracttype]
#[derive(Clone)]
pub struct License {
    pub holder: Address,
    pub profession: String,
    pub issuer: Address,
    pub issued_at: u64,
    pub valid: bool,
}

#[contract]
pub struct LicenseContract;

#[contractimpl]
impl LicenseContract {
    // Issue a new license
    pub fn issue_license(
        env: Env,
        id: Symbol,
        holder: Address,
        profession: String,
        issuer: Address,
    ) {
        let license = License {
            holder,
            profession,
            issuer: issuer.clone(),
            issued_at: env.ledger().timestamp(),
            valid: true,
        };

        issuer.require_auth();

        env.storage().instance().set(&id, &license);
    }

    // Verify if a license exists and is valid
    pub fn verify_license(env: Env, id: Symbol) -> bool {
        if let Some(license) = env.storage().instance().get::<Symbol, License>(&id) {
            return license.valid;
        }
        false
    }

    // Revoke a license
    pub fn revoke_license(env: Env, id: Symbol, issuer: Address) {
        issuer.require_auth();

        if let Some(mut license) = env.storage().instance().get::<Symbol, License>(&id) {
            if license.issuer == issuer {
                license.valid = false;
                env.storage().instance().set(&id, &license);
            }
        }
    }

    // Get license details
    pub fn get_license(env: Env, id: Symbol) -> Option<License> {
        env.storage().instance().get(&id)
    }
}