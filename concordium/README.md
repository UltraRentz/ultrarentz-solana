# UltraRentz Deposit Agent on Concordium

**Private for tenants. Accountable for agents.**

UltraRentz already runs rent deposits on Solana (the rest of this repo). This folder adds an **accountable AI Deposit Agent on Concordium**: an agent that holds a tenant's deposit, proposes a fair release with a reason for every deduction, and **cannot move a penny unless the landlord and the tenant both agree.** Every step is recorded on chain and traces back to a verified owner.

Built for the Concordium Trusted Agents Hackathon (Encode x Concordium), December 2026.

> **Simulated deposits only.** Everything runs on Concordium testnet with test tokens, shown as pounds (1 test CCD = £1). No real money.

## The problem

- **Renters lose money to fake landlords.** UK renters reported losing £12.8m to rental fraud in 2025/26 ([Property Reporter, from Action Fraud FOI data](https://www.propertyreporter.co.uk/rental-fraud-falls-by-18-but-losses-increase.html)).
- **Tenants hand their passport to everyone.** Every copy is a breach risk.
- **Getting a deposit back is slow and unclear,** and landlords carry the admin and the dispute risk.
- **AI is starting to make these decisions.** When an agent decides deductions or moves money, someone has to answer: who owns it, what did it decide, and why?

## The user flow (simulated £750 deposit)

| # | Who | Where | What happens |
| --- | --- | --- | --- |
| 1 | Landlord | Concordium deploy tool | Creates the deposit contract: tenant, agent, £750, check-in report hash |
| 2 | Tenant | UltraRentz app → **Deposit Agent (Concordium)** tab | Connects the Concordium wallet, clicks **Pay £750 deposit** |
| 3 | Agent | Agent service (runs by itself) | Receives the check-out report, checks the check-in report matches the hash agreed at move-in, records the check-out hash |
| 4 | Agent | Agent service | Runs the AI comparison and posts the proposal: £652.50 back, £97.50 deducted, with reasons. Prints a link for both parties |
| 5 | Tenant and landlord | UltraRentz app (the agent's link) | See each deduction and its reason, and a check that the proposal matches the hash on chain. Each clicks **Approve** or **Object** |
| 6 | Contract | On chain | Both approve → pays out instantly. Either objects → funds freeze and the dispute is recorded |
| 7 | Anyone | App timeline + CCDExplorer | Every step, traced back to the agent's verified owner |

## Guardrails enforced by the contract

| Rule | Why |
| --- | --- |
| Deposit paid in full, by the named tenant | No partial or wrong-sender deposits |
| The agent can never propose more than the deposit | AI output is bounded by code |
| No release without **both** approvals | The AI can't move money on its own |
| Objection freezes the funds and logs an evidence hash | Disputes are recorded, not hidden |
| A frozen deposit releases when both sides submit the same settlement | Funds are never trapped, e.g. after a scheme adjudication |
| The agent pauses itself if the contract's balance doesn't match its status | Unexpected money movement stops the agent |
| A pause only removes the agent's powers; the humans can still approve or settle | A pause never traps the tenant's money |
| Unpausing needs both landlord and tenant | The agent can't switch itself back on |
| Only hashes on chain | No personal data on a ledger that can't delete it |

## What's here

```
concordium/contract/        Rust smart contract (concordium-std 11) + 8 unit tests
concordium/agent/agent.mjs  The agent service: signs its own transactions with the Agent account's key
concordium/agent/proposal.mjs  The AI comparison (Claude API, or a free rule-based fallback)
concordium/agent/propose.mjs   Dry run of the AI step, no blockchain
app/src/components/ConcordiumAgentView.tsx  The "Deposit Agent (Concordium)" tab
app/src/lib/concordium.ts   Reads the contract and builds wallet transactions
```

## Run it end to end (testnet)

### 1. One-time setup

```bash
rustup update
rustup target add wasm32v1-none
cargo install --locked cargo-concordium   # v5 or later
```

In Chrome, install the **Concordium Wallet for Web**. Create a testnet identity with the test identity provider, then **three accounts**: Landlord, Tenant, Agent. Request test CCD from the faucet for each (the tenant needs at least 750 plus a little for fees).

Export the **Agent** account's key from the wallet (account settings → export private key). Save the `.export` file inside `concordium/agent/`. **Never commit it or share it.** It's git-ignored.

### 2. Test and build the contract

```bash
cd concordium/contract
cargo test
cargo concordium build --schema-embed --out concordium-out/module.wasm.v1
```

### 3. Landlord: deploy and create the deposit

```bash
cd concordium/agent
npm install
node propose.mjs examples/checkin.json examples/checkout.json 750
```

This prints the `init` parameters. Open the **Smart Contract Deploy Tool** (https://sctools.mainnet.concordium.software/, choose Testnet), connect the wallet with the **Landlord** account, upload `module.wasm.v1`, deploy it, then initialise `ultrarentz_deposit` with those parameters (paste in the Tenant and Agent addresses). Note the **contract number (index)**.

### 4. Start the agent

```bash
node agent.mjs --contract <INDEX> --key <agent>.export --checkin examples/checkin.json
```

It waits for the tenant's deposit.

### 5. Tenant: pay the deposit

Open the app's **Deposit Agent (Concordium)** tab (`npm run app` from the repo root, or the live site), enter the contract number, switch the wallet to **Tenant**, connect, and click **Pay £750 deposit**.

### 6. Move-out: give the agent the check-out report

Stop the agent (Ctrl+C) and restart it with the report:

```bash
node agent.mjs --contract <INDEX> --key <agent>.export --checkin examples/checkin.json --checkout examples/checkout.json
```

It records the report, runs the AI, posts the proposal, and prints a link.

### 7. Approve or object

Open the link. Switch the wallet to **Landlord**, approve. Switch to **Tenant**, approve. The contract pays £652.50 to the tenant and £97.50 to the landlord. For the objection replay, create a second deposit and click **Object** instead.

**AI mode:** set `ANTHROPIC_API_KEY` before starting the agent to have Claude write the proposal (billed per use by Anthropic). Without a key, the free rule-based fallback runs, so the demo always works.

## Concordium components

| Component | Status |
| --- | --- |
| Concordium ID: identity-backed accounts for landlord, tenant and agent | **Used.** The agent's account is opened from the landlord's identity |
| Smart contract with an on-chain audit trail | **Used** |
| Agent signing its own transactions with guardrails | **Used** (agent service) |
| Agent Registry + Verified by Concordium badge | Next: register the agent and publish its Agent Card |
| Verify and Access age check (over 18, no data stored) | Designed; next |
| Protocol-Level Token deposit (stablecoin) | Designed; the MVP holds test CCD |
| Sponsored transactions (no fees for tenants) | Designed; next |
| x402: the agent pays an inspection agent per report | Designed; the MVP uses a supplied report file |

## Path to production

- **Trials with landlords across the UK,** alongside an **approved deposit protection scheme.** UltraRentz is the front end and evidence layer; the scheme is the legal holder. We don't claim to replace deposit protection.
- **First product to sell now:** the AI check-in vs check-out comparison and evidence pack, which works alongside a landlord's existing scheme.
- **Tenants never touch crypto:** the branded app embeds the Concordium wallet SDK; tenants verify once (Global FinReg on mainnet) and never see a fee.
- **Business identity:** landlord companies and letting agents verify as companies; those with an LEI are fast-tracked.
- **Spending limits move to the protocol** when Protocol-Level Locks ship.
- **Before mainnet:** an independent security audit of the contract.
- **Who pays:** landlords and letting agents, per tenancy. Not tenants: the Tenant Fees Act 2019 bans most tenant fees in England.

## Status

Testnet only. Unaudited. Simulated deposits only.
