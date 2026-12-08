# UltraRentz Deposit Agent: hackathon submission

Concordium Trusted Agents Hackathon (Encode x Concordium). Paste-ready text for each submission field.

## Description

Renters lose millions to fake landlords, hand their passport to everyone, and wait weeks to learn why their deposit was cut. Now AI agents are starting to make those calls. **UltraRentz Deposit Agent** adds accountability to UltraRentz, our rent-deposit platform: private for tenants, accountable for agents.

A tenant pays a simulated £750 deposit into a Concordium smart contract, not to the landlord. At move-out, the Deposit Agent, which runs on its own account opened from the landlord's Concordium identity, checks the check-in report against the hash agreed at move-in, records the check-out report, and uses AI to propose a split with a plain-English reason for every deduction. The agent cannot pay anyone: the contract releases funds only when the landlord and the tenant both approve. If either objects, the funds freeze and the dispute is recorded. If money in the contract ever doesn't match its status, the agent pauses itself, and only both humans together can switch it back on.

Only hashes go on chain, never personal data. Every step is an on-chain event, so the full audit trail, from each agent decision back to its accountable owner, can be read on CCDExplorer.

**How it works:** Rust smart contract (concordium-std 11) with guardrails enforced in code; a Node agent service that signs its own transactions; and a new "Deposit Agent (Concordium)" tab in the existing UltraRentz React app, where tenant and landlord pay, review the proposal (checked against its on-chain hash), approve, object or settle.

**Concordium components used:** Concordium ID (identity-backed accounts for landlord, tenant and agent, with the agent's account opened from the landlord's identity); smart contracts on testnet with an on-chain audit trail; the Concordium Wallet for Web; [Agent Registry and Verified by Concordium badge: ADD ONLY IF REGISTERED].

## Public code repository

https://github.com/UltraRentz/ultrarentz-solana (Concordium work: `concordium/` and the app's Deposit Agent tab)

## Demo video

[YouTube link, unlisted]

## CCDExplorer link

[Contract link from the app's "Full audit trail on CCDExplorer" button]

## Path to production

- **Trials with landlords across the UK,** run alongside an approved deposit protection scheme. UltraRentz is the front end and evidence layer; the scheme is the legal holder. We don't claim to replace deposit protection, which the law requires in all four UK nations.
- **First product to sell now:** the AI check-in vs check-out comparison and evidence pack, which works alongside a landlord's existing scheme with no money held by us.
- **Who pays:** landlords and letting agents, per tenancy. Not tenants: the Tenant Fees Act 2019 bans most tenant fees in England.
- **Tenants never touch crypto:** the branded app embeds the Concordium wallet SDK; tenants verify once (Global FinReg on mainnet) and pay no network fees (sponsored transactions).
- **Real money:** a pound-denominated Protocol-Level Token, with a regulated on-ramp, once the scheme partnership is in place.
- **Verified businesses:** landlord companies and letting agents verify as companies; those with an LEI are fast-tracked.
- **Agent payments:** the Deposit Agent pays independent inventory clerks per report via x402.
- **Stronger guardrails:** spending limits move from our contract to the protocol when Protocol-Level Locks ship.
- **Before mainnet:** an independent security audit of the contract, and the Agent Registry badge checked by other agents over MCP.

## Built vs next (for honesty with judges)

| Built and demoed | Designed, next |
| --- | --- |
| Deposit contract with guardrails, 8 tests | Verify and Access age check |
| Agent service signing its own transactions, self-pause | Sponsored transactions |
| AI proposal with reasons, hash on chain | Protocol-Level Token (stablecoin) deposits |
| App tab: pay, approve, object, settle, timeline | x402 inspection payments |
| Identity-backed accounts | Agent Registry MCP lookups |
