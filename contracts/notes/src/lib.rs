#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, token, Address, Env, String, Symbol, Vec};

// Representasi status dari setiap tugas/bounty
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum BountyStatus {
    Open = 0,
    InProgress = 1,
    Submitted = 2,
    Approved = 3,
}

// Struktur data utama untuk menyimpan informasi tugas
#[contracttype]
#[derive(Clone, Debug)]
pub struct Bounty {
    id: u64,
    creator: Address,
    hunter: Option<Address>, // Menggunakan Option karena di awal belum ada yang mengambil
    amount: i128,            // Jumlah token (XLM/USDC) yang dikunci
    title: String,
    proof: Option<String>,   // Link bukti penyelesaian (misal: GitHub/Drive)
    status: BountyStatus,
}

// Storage key untuk data daftar bounty
const BOUNTY_DATA: Symbol = symbol_short!("BOUNTY_D");

#[contract]
pub struct EduBountyContract;

#[contractimpl]
impl EduBountyContract {

    // 1. Fungsi untuk melihat semua tugas yang tersedia
    pub fn get_bounties(env: Env) -> Vec<Bounty> {
        return env.storage().instance().get(&BOUNTY_DATA).unwrap_or(Vec::new(&env));
    }

    // 2. Fungsi untuk membuat tugas baru sekaligus mengunci token (Escrow)
    pub fn create_bounty(env: Env, creator: Address, token_address: Address, amount: i128, title: String) -> String {
        // Memastikan transaksi ini ditandatangani oleh pembuat tugas
        creator.require_auth();

        // Menarik token dari dompet creator ke dalam smart contract sebagai jaminan
        let token_client = token::Client::new(&env, &token_address);
        token_client.transfer(&creator, &env.current_contract_address(), &amount);

        let mut bounties: Vec<Bounty> = env.storage().instance().get(&BOUNTY_DATA).unwrap_or(Vec::new(&env));
        
        let bounty = Bounty {
            id: env.prng().gen::<u64>(),
            creator: creator,
            hunter: None,
            amount: amount,
            title: title,
            proof: None,
            status: BountyStatus::Open,
        };
        
        bounties.push_back(bounty);
        env.storage().instance().set(&BOUNTY_DATA, &bounties);
        
        return String::from_str(&env, "Tugas berhasil dibuat dan dana dikunci");
    }

    // 3. Fungsi bagi mahasiswa untuk mengambil/mengklaim tugas
    pub fn claim_bounty(env: Env, hunter: Address, id: u64) -> String {
        hunter.require_auth();
        let mut bounties: Vec<Bounty> = env.storage().instance().get(&BOUNTY_DATA).unwrap_or(Vec::new(&env));

        for i in 0..bounties.len() {
            let mut bounty = bounties.get(i).unwrap();
            if bounty.id == id {
                if bounty.status != BountyStatus::Open {
                    return String::from_str(&env, "Tugas sudah diambil atau selesai");
                }
                
                // Daftarkan pengambil tugas dan ubah statusnya
                bounty.hunter = Some(hunter.clone());
                bounty.status = BountyStatus::InProgress;

                bounties.set(i, bounty);
                env.storage().instance().set(&BOUNTY_DATA, &bounties);
                return String::from_str(&env, "Tugas berhasil kamu ambil");
            }
        }

        return String::from_str(&env, "Tugas tidak ditemukan");
    }

    // 4. Fungsi bagi mahasiswa untuk mengumpulkan bukti pekerjaan
    pub fn submit_proof(env: Env, hunter: Address, id: u64, proof: String) -> String {
        hunter.require_auth();
        let mut bounties: Vec<Bounty> = env.storage().instance().get(&BOUNTY_DATA).unwrap_or(Vec::new(&env));

        for i in 0..bounties.len() {
            let mut bounty = bounties.get(i).unwrap();
            if bounty.id == id {
                if bounty.hunter != Some(hunter.clone()) {
                    return String::from_str(&env, "Kamu bukan pencari tugas yang terdaftar");
                }
                if bounty.status != BountyStatus::InProgress {
                    return String::from_str(&env, "Status tugas tidak valid untuk pengumpulan");
                }

                bounty.proof = Some(proof.clone());
                bounty.status = BountyStatus::Submitted;

                bounties.set(i, bounty);
                env.storage().instance().set(&BOUNTY_DATA, &bounties);
                return String::from_str(&env, "Bukti tugas berhasil dikirim");
            }
        }

        return String::from_str(&env, "Tugas tidak ditemukan");
    }

    // 5. Fungsi bagi pembuat tugas untuk memverifikasi dan mencairkan dana otomatis
    pub fn approve_bounty(env: Env, creator: Address, token_address: Address, id: u64) -> String {
        creator.require_auth();
        let mut bounties: Vec<Bounty> = env.storage().instance().get(&BOUNTY_DATA).unwrap_or(Vec::new(&env));

        for i in 0..bounties.len() {
            let mut bounty = bounties.get(i).unwrap();
            if bounty.id == id {
                if bounty.creator != creator {
                    return String::from_str(&env, "Hanya pembuat tugas yang bisa menyetujui");
                }
                if bounty.status != BountyStatus::Submitted {
                    return String::from_str(&env, "Tugas belum mengumpulkan bukti");
                }

                let hunter_address = bounty.hunter.clone().unwrap();

                // Kontrak mencairkan token yang dikunci langsung ke dompet mahasiswa (hunter)
                let token_client = token::Client::new(&env, &token_address);
                token_client.transfer(&env.current_contract_address(), &hunter_address, &bounty.amount);

                bounty.status = BountyStatus::Approved;

                bounties.set(i, bounty);
                env.storage().instance().set(&BOUNTY_DATA, &bounties);
                return String::from_str(&env, "Tugas disetujui, dana otomatis ditransfer ke mahasiswa");
            }
        }

        return String::from_str(&env, "Tugas tidak ditemukan");
    }
}

mod test;