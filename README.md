# clan_treasury

## Project Title
clan_treasury

## Project Description
clan_treasury is a Soroban smart contract that lets gaming clans keep a transparent, on-chain treasury. Each clan is identified by a short `Symbol` (for example `"DRGN"` or `"NVLT"`) and is owned by a single admin — typically the clan leader — who is the only one allowed to move funds out. Any player (member or sponsor) can deposit into the clan's pool, and the contract records both the current balance and the lifetime deposit total so the community can verify how the war chest has grown over time. Unlike a multi-signature guild bank, clan_treasury intentionally uses a single-admin model for simplicity: one accountable signer, fully auditable history.

## Project Vision
The long-term vision is to make every gaming clan — from a 5-person ranked team to a 500-member MMO guild — operate with the same financial transparency as a small DAO, but without the operational overhead of governance proposals. By anchoring the clan treasury on Stellar, we get sub-second finality, fees that are effectively zero, and a globally readable ledger that any tool, leaderboard, or tournament organizer can integrate with. Eventually the same primitive can power prize pools, in-game taxes, sponsorship deals and inter-clan transfers.

## Key Features
- **Clan creation** — `create_clan(admin, clan_id, name)` registers a new treasury owned by a single admin. Re-registering an existing `clan_id` is rejected.
- **Open deposits** — `deposit(member, clan_id, amount)` lets any player top up the war chest; per-member cumulative totals are tracked.
- **Admin-only withdrawals** — `withdraw(admin, clan_id, recipient, amount)` is gated by `require_auth()` on the registered admin, and panics on insufficient balance.
- **Transparent reads** — `treasury_balance`, `total_deposits`, `get_clan_info` and `total_clans` expose the full state for leaderboards, dashboards and explorers.
- **On-chain statistics** — global `TotalClans` counter and per-clan lifetime-deposit metric make it trivial to rank clans by community contribution.
- **No-asset bookkeeping mode** — the contract tracks balances numerically; integrating a Stellar asset (XLM or a custom token) is a one-line addition via the `token` interface.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** gaming dApp — see `contracts/clan_treasury/src/lib.rs` for the full clan_treasury business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `<tCD3K55S3TU7NPGH2GSWPRRR55JG5AAGCDXL7AD2IWOREPXVXY3LPWLXE>`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/993a1664c50def96fc480b034dbceaeab8ab39365984c1457a00b365de0c0bf4`
- **Screenshot of deployed contract on Stellar Expert:**
  `_(https://prnt.sc/QD002KW0epzt)_`


## Future Scope
- **Real asset transfers** — wire the contract to a Stellar asset (native XLM or a custom game token) so `deposit`/`withdraw` actually move tokens using `soroban_sdk::token`.
- **Multi-admin / threshold signatures** — extend the single-admin model into an N-of-M signer scheme (the natural evolution toward a true guild bank).
- **Spending proposals** — let members file on-chain proposals (e.g. "buy tournament entry for 200 XLM") and have the admin approve/reject them with an audit trail.
- **Clan-to-clan transfers** — direct peer-to-peer treasury moves between two registered clans, useful for alliances and prize settlements.
- **Off-chain indexer** — a backend service that watches the contract and pushes events to a leaderboard UI, Discord bot or in-game overlay.
- **Reputation system** — weight the per-member deposit totals to compute a contribution score that tournaments can use for seeding.
- **Tournament escrow module** — a sibling contract that locks a portion of a clan's balance for a specific event and releases it to the winner.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `clan_treasury` (gaming)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
