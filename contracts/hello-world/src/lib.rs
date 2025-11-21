#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, String};

#[contracttype]
#[derive(Clone)]
pub struct Equipment {
    pub owner: Address,
    pub name: String,
    pub rent_price_per_hour: u64,
    pub deposit_amount: u64,
    pub is_available: bool,
}

#[contracttype]
#[derive(Clone)]
pub struct RentalContract {
    pub renter: Address,
    pub equipment_owner: Address,
    pub equipment_name: String,
    pub rent_start: u64,
    pub rent_end: u64,
    pub deposit_paid: u64,
    pub rent_fee: u64,
    pub damage_fee: u64,
    pub is_active: bool,
    pub is_deposit_refunded: bool,
}

#[contracttype]
pub enum EquipmentKey {
    ByName(String),
}

#[contracttype]
pub enum RentalKey {
    ById(u64),
}

#[contract]
pub struct ChainRentService;

#[contractimpl]
impl ChainRentService {
    // Register equipment
    pub fn register_equipment(
        env: Env,
        name: String,
        rent_price_per_hour: u64,
        deposit_amount: u64,
    ) {
        let owner = env.current_contract_address(); // FIX

        let store = env.storage().persistent();
        let key = EquipmentKey::ByName(name.clone());

        if store.has(&key) {
            panic!("Equipment already registered");
        }

        let e = Equipment {
            owner,
            name,
            rent_price_per_hour,
            deposit_amount,
            is_available: true,
        };

        store.set(&key, &e);
    }

    // Start rental
    pub fn start_rental(env: Env, equipment_name: String, rent_duration_hours: u64) -> u64 {
        let renter = env.current_contract_address(); // FIX

        let store = env.storage().persistent();

        let equipment_key = EquipmentKey::ByName(equipment_name.clone());

        let mut equipment: Equipment =
            store.get(&equipment_key).unwrap_or_else(|| panic!("Equipment not found"));

        if !equipment.is_available {
            panic!("Equipment not available");
        }

        let now = env.ledger().timestamp();
        let rent_end = now + rent_duration_hours * 3600;

        let deposit = equipment.deposit_amount;
        let rent_fee = rent_duration_hours * equipment.rent_price_per_hour;

        equipment.is_available = false;
        store.set(&equipment_key, &equipment);

        let rental = RentalContract {
            renter,
            equipment_owner: equipment.owner.clone(),
            equipment_name,
            rent_start: now,
            rent_end,
            deposit_paid: deposit,
            rent_fee,
            damage_fee: 0,
            is_active: true,
            is_deposit_refunded: false,
        };

        // rental counter
        let count_key = String::from_str(&env, "rental_count");
        let mut rental_count: u64 = store.get(&count_key).unwrap_or(0);
        rental_count += 1;

        store.set(&count_key, &rental_count);
        store.set(&RentalKey::ById(rental_count), &rental);

        rental_count
    }

    // End rental
    pub fn end_rental(env: Env, rental_id: u64, damage_fee: u64) {
        let store = env.storage().persistent();

        let mut rental: RentalContract =
            store
                .get(&RentalKey::ById(rental_id))
                .unwrap_or_else(|| panic!("Rental not found"));

        if !rental.is_active {
            panic!("Rental already ended");
        }

        let now = env.ledger().timestamp();
        rental.rent_end = if now > rental.rent_end { now } else { rental.rent_end };

        rental.damage_fee = damage_fee;

        let _total_fee = rental.rent_fee + rental.damage_fee;

        rental.is_active = false;
        rental.is_deposit_refunded = true;

        store.set(&RentalKey::ById(rental_id), &rental);

        let equipment_key = EquipmentKey::ByName(rental.equipment_name.clone());

        let mut equipment: Equipment =
            store.get(&equipment_key).unwrap_or_else(|| panic!("Equipment not found"));

        equipment.is_available = true;
        store.set(&equipment_key, &equipment);
    }

    // View rental details
    pub fn get_rental_details(env: Env, rental_id: u64) -> RentalContract {
        env.storage()
            .persistent()
            .get(&RentalKey::ById(rental_id))
            .unwrap_or_else(|| panic!("Rental not found"))
    }

    // View equipment details
    pub fn get_equipment_info(env: Env, equipment_name: String) -> Equipment {
        env.storage()
            .persistent()
            .get(&EquipmentKey::ByName(equipment_name))
            .unwrap_or_else(|| panic!("Equipment not found"))
    }
}
