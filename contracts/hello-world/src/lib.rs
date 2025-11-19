#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, log, symbol_short, Address, Env, String, Symbol,
};

// Structure to track donation details
#[contracttype]
#[derive(Clone)]
pub struct Donation {
    pub donor: Address,
    pub cause_id: u64,
    pub amount: i128,
    pub timestamp: u64,
    pub is_disbursed: bool,
}

// Structure to track charity cause
#[contracttype]
#[derive(Clone)]
pub struct Cause {
    pub cause_id: u64,
    pub name: String,
    pub total_received: i128,
    pub total_disbursed: i128,
    pub is_active: bool,
}

// Storage keys
const DONATION_COUNT: Symbol = symbol_short!("DON_CNT");
const CAUSE_COUNT: Symbol = symbol_short!("CAU_CNT");

// Mapping for donations and causes
#[contracttype]
pub enum DonationBook {
    Donation(u64),
}

#[contracttype]
pub enum CauseBook {
    Cause(u64),
}

#[contract]
pub struct CharityFlowContract;

#[contractimpl]
impl CharityFlowContract {
    // Create a new charity cause
    pub fn create_cause(env: Env, name: String) -> u64 {
        let mut cause_count: u64 = env.storage().instance().get(&CAUSE_COUNT).unwrap_or(0);
        cause_count += 1;

        let new_cause = Cause {
            cause_id: cause_count,
            name: name.clone(),
            total_received: 0,
            total_disbursed: 0,
            is_active: true,
        };

        env.storage()
            .instance()
            .set(&CauseBook::Cause(cause_count), &new_cause);
        env.storage().instance().set(&CAUSE_COUNT, &cause_count);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Cause created with ID: {}", cause_count);
        cause_count
    }

    // Make a donation to a specific cause
    pub fn make_donation(env: Env, donor: Address, cause_id: u64, amount: i128) -> u64 {
        donor.require_auth();

        // Verify cause exists and is active
        let mut cause = Self::view_cause(env.clone(), cause_id);
        if !cause.is_active || cause.cause_id == 0 {
            panic!("Invalid or inactive cause");
        }

        let mut donation_count: u64 = env.storage().instance().get(&DONATION_COUNT).unwrap_or(0);
        donation_count += 1;

        let timestamp = env.ledger().timestamp();

        let new_donation = Donation {
            donor: donor.clone(),
            cause_id,
            amount,
            timestamp,
            is_disbursed: false,
        };

        // Update cause total
        cause.total_received += amount;

        env.storage()
            .instance()
            .set(&DonationBook::Donation(donation_count), &new_donation);
        env.storage()
            .instance()
            .set(&CauseBook::Cause(cause_id), &cause);
        env.storage()
            .instance()
            .set(&DONATION_COUNT, &donation_count);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(
            &env,
            "Donation ID: {} made to Cause ID: {}",
            donation_count,
            cause_id
        );
        donation_count
    }

    // Disburse funds for a donation (admin function)
    pub fn disburse_donation(env: Env, donation_id: u64) {
        let mut donation = Self::view_donation(env.clone(), donation_id);

        if donation.amount == 0 {
            panic!("Donation not found");
        }

        if donation.is_disbursed {
            panic!("Donation already disbursed");
        }

        // Mark as disbursed
        donation.is_disbursed = true;

        // Update cause disbursed amount
        let mut cause = Self::view_cause(env.clone(), donation.cause_id);
        cause.total_disbursed += donation.amount;

        env.storage()
            .instance()
            .set(&DonationBook::Donation(donation_id), &donation);
        env.storage()
            .instance()
            .set(&CauseBook::Cause(donation.cause_id), &cause);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Donation ID: {} disbursed", donation_id);
    }

    // View donation details
    pub fn view_donation(env: Env, donation_id: u64) -> Donation {
        env.storage()
            .instance()
            .get(&DonationBook::Donation(donation_id))
            .unwrap_or(Donation {
                donor: Address::from_string(&String::from_str(
                    &env,
                    "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
                )),
                cause_id: 0,
                amount: 0,
                timestamp: 0,
                is_disbursed: false,
            })
    }

    // View cause details
    pub fn view_cause(env: Env, cause_id: u64) -> Cause {
        env.storage()
            .instance()
            .get(&CauseBook::Cause(cause_id))
            .unwrap_or(Cause {
                cause_id: 0,
                name: String::from_str(&env, "Not Found"),
                total_received: 0,
                total_disbursed: 0,
                is_active: false,
            })
    }
}
