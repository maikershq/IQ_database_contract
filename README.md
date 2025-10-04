#  IQ Database Program (Solana / Anchor)

A lightweight **on-chain database registry system**, designed for fast and verifiable catalog management on Solana.  
This program defines a **Root PDA** for each creator and allows registering **Table PDAs** deterministically from long hierarchical paths (e.g., `university/major/finance/studentlist/...`) using keccak hashing.

The actual catalog structure is stored off-chain (e.g., using Code-In inscriptions), while the on-chain state acts as a verifiable index and permission layer.

---

## Features

- **Root Initialization**
    - Creates a deterministic Root PDA using the creator's wallet.
    - Generates a `database_id` inside the contract (keccak-based).
    - Stores:
        - `creator`: the wallet that initialized the root.
        - `database_id`: generated using creator + timestamp + slot.
        - `tables_catalog_address`: external reference (e.g., Code-In txid).
        - `authorized_users`: list of pubkeys allowed to modify the root.

- **Catalog Syncing**
    - Catalog structure is stored externally as plain text (JSON/map), typically using Code-In inscriptions.
    - The program stores only the **inscription txid** as `tables_catalog_address` for quick lookup.

- **Table Creation**
    - Users can create lightweight Table PDAs using **the hash of a long path string**.
    - Table PDA stores only `bump` — no heavy schema data on-chain.
    - The path structure can be arbitrarily long (e.g. `university/major/finance/studentlist/...`).
    - The hash is used as PDA seed to support **fast, deterministic lookup** by path hash.

---

## 📜 Instruction Overview

### 🟢 `initialize_root`

```rust
pub fn initialize_root(ctx: Context<InitializeRoot>) -> Result<()>;
```

- Derives the Root PDA from:
  ```
  seeds = ["root", program_id, creator_pubkey]
  ```
- Sets:
    - `creator`
    - `database_id` (generated inside program)
    - Empty `tables_catalog_address`
    - `authorized_users = [creator]`

---

### 📝 `update_root`

```rust
pub fn update_root(
    ctx: Context<UpdateRoot>,
    tables_catalog_address: Option<String>,
    authorized_users: Option<Vec<Pubkey>>,
) -> Result<()>;
```

- Updates the external catalog txid and/or the list of authorized users.
- Access restricted to signers in `authorized_users`.
- `tables_catalog_address` max length: 88
- `authorized_users` max length: 10

---

### 🧱 `create_table`

```rust
pub fn create_table(
    ctx: Context<CreateTable>,
    database_id: u64,
    table_name: String,
) -> Result<()>;
```

- Derives a new Table PDA using:
  ```
  seeds = ["table", program_id, database_id_le_bytes, keccak256(table_name)]
  ```
- `table_name` can be a long structured path string.
- Signer must be in the root’s `authorized_users`.
- Table PDA currently stores only `bump`.
- Path lookup is done client-side by hashing the path string again and finding the PDA.

---

## 🧱 Account Structures

### **Root PDA**
```rust
#[account]
pub struct RootPda {
    pub creator: Pubkey,
    pub database_id: u64,
    pub tables_catalog_address: String,
    pub authorized_users: Vec<Pubkey>,
}
```

- Seed: `["root", program_id, creator_pubkey]`

| Field                     | Type       | Description                                      |
|---------------------------|------------|--------------------------------------------------|
| `creator`                 | `Pubkey`   | Wallet that initialized the root                |
| `database_id`             | `u64`      | Generated database id (keccak)                     |
| `tables_catalog_address`  | `String`   | External reference (e.g., Code-In inscription)  |
| `authorized_users`        | `Vec<Pubkey>` | Access control list (max 10 users)             |

---

### **Table PDA**
```rust
#[account]
pub struct TablePda {
    pub bump: u8,
}
```

- Seed: `["table", program_id, database_id_le_bytes, keccak256(path)]`
- Lightweight account used only as index & verification point.

---

## 🌐 External Catalog

The entire catalog structure is inscribed as **plain text** (e.g., JSON) using Code-In or another inscription system.  
Clients can:
- Fetch catalog text off-chain quickly (like Web2)
- Derive table path → keccak hash → PDA address deterministically
- Interact with Table PDA for verification / permission checks

---

## 🚀 Deployment & IDL

### Build
```bash
anchor build --verifiable
```

### Deploy (Devnet example)
```bash
solana config set --url https://api.devnet.solana.com
solana program deploy   --keypair ~/.config/solana/id.json   --program-id target/deploy/iq_database-keypair.json   target/verifiable/iq_database.so
```

### Upload IDL
```bash
anchor idl init <PROGRAM_ID> target/idl/iq_database.json   --provider.cluster devnet   --provider.wallet ~/.config/solana/id.json
```

### Upgrade IDL (after changes)
```bash
anchor idl upgrade <PROGRAM_ID> target/idl/iq_database.json   --provider.cluster devnet   --provider.wallet ~/.config/solana/id.json
```

---

## 📝 TODO

- [ ] Add optional metadata to Table PDA (e.g. schema hash, created_by)
- [ ] Add query helpers for listing tables
- [ ] Add Merkle-based write auth (optional)
- [ ] Integration hooks with Code-In for auto catalog updates

---
