# Founder mastery plan: what Ben needs to know to convince investors

_Written 29 Nov 2026. Target: the Alliance application (27 Jan 2027), then YC and other accelerators._

## The principle
Investors don't ask "can this founder do everything?" They ask "can this founder build the core, keep real money safe, and hire for the rest?" So each area below is at one of three levels:

- **MASTER**: you build it yourself and can answer any technical question about it.
- **INTEGRATE**: you can choose a provider, wire it in, and explain the risks. You don't build it from scratch.
- **UNDERSTAND + HIRE**: you can explain it to an investor and judge a hire's work. A specialist builds it.

| # | Vision item | Level | Why that level |
|---|---|---|---|
| 1 | Fiat-to-crypto on-ramp | INTEGRATE | Regulated. Use a licensed provider; never build your own. |
| 2 | Paymaster (gasless for users) | **MASTER** | Your account abstraction specialism. Your personal edge. |
| 3 | ZK proofs for privacy | UNDERSTAND + HIRE | Deep specialist field; only needed later. |
| 4 | Multisig | INTEGRATE | Use Squads (Solana) / Safe (Ethereum). Never write your own. |
| 5 | DAO for disputes | **MASTER** | Core of UltraRentz. Already built (jury, lower median). |
| 6 | Oracle for token prices | INTEGRATE | Use Pyth (Solana) / Chainlink (Ethereum). |
| 7 | DeFi: one lending platform | **MASTER** | Where deposits earn yield. Real money at risk. |
| 8 | Web3 security | **MASTER** | The single biggest thing investors check for a deposit product. |

---

## 1. Knowledge (what you must understand)

### Product and market
- Deposit law: England's Housing Act 2004 schemes (custodial vs insured, the 30-day protection rule); Ireland's RTB, the uncommenced 2015 Act, and the one-month deposit cap.
- The numbers in `PROBLEM_EVIDENCE.md`, by heart.
- Unit economics: revenue per tenancy, yield share, cost per user, what one letting agent is worth per year.

### Regulation (investors will ask; check current rules before quoting)
- UK: FCA cryptoasset registration and anti-money-laundering rules; financial promotions rules for marketing crypto products.
- Ireland/EU: MiCA (crypto-asset service providers) and the Central Bank of Ireland.
- Stablecoins under MiCA (which USDC/EURC products can be offered in the EU).
- GDPR: personal data never goes on-chain; only hashes of evidence.
- Why a licensed on-ramp partner keeps UltraRentz out of the regulated-money business at the start.

### Crypto economics
- Where yield comes from (borrowers paying interest), and what can go wrong: bad debt, liquidity crunches (can't withdraw), depegs.
- Oracle risk: stale or manipulated prices.
- Custody: who controls keys, upgrades and the treasury.

### Business
- Fundraising basics: SAFE notes, dilution, what pre-seed investors look for.
- Sales to letting agents: their workflow, their pain (dispute admin time), and what they'll pay for.
- Company setup: entity, bank account, terms of service, privacy policy.

---

## 2. Skills

| Skill | What "good enough for investors" looks like |
|---|---|
| Smart contract design | You can explain every account, PDA and state transition in UltraRentz without notes |
| Security thinking | You can list the top attacks on your own program and show the test that stops each one |
| Testing | Unit + integration + fuzz tests, run automatically on every push |
| Shipping | A live app that real users touch, updated weekly |
| Customer discovery | 30+ conversations logged across landlords, agents, universities and students |
| Selling | At least 2–3 letting agents on a letter of intent or a paid pilot |
| Pitching | A 3-minute pitch and a 1-page memo you can deliver without slides |
| Hiring and leading | You can write a role description and judge a candidate's code |
| Writing | Clear docs, blog posts and a public security write-up |

---

## 3. Tooling mastery

### Solana (main product)
- **Anchor**, Solana CLI, `cargo build-sbf`, program upgrades and upgrade authority
- **Testing:** LiteSVM or Bankrun (fast tests), **Surfpool** (mainnet fork), Trident (fuzzing)
- **RPC/infra:** Helius (or similar), program logs, explorers (Solscan, Solana Explorer)
- **Squads** multisig for upgrade authority and treasury
- **Pyth** price feeds
- **Jupiter Lend** (already integrated)

### Ethereum (second product)
- **Foundry** (forge, cast, anvil, fuzz and invariant tests); Hardhat is fine to know but Foundry is the standard
- **ERC-4337 stack:** EntryPoint, bundlers, paymasters (verifying and ERC-20 paymasters), smart accounts
- **Safe** multisig
- **Chainlink** price feeds
- **Aave v3** (the one lending platform to know on the Ethereum side)
- Static analysis: **Slither**, **Aderyn**; fuzzing: **Echidna** or **Medusa**

### Front end and operations
- React + Vite, wallet adapters, **viem/wagmi** (Ethereum), **@solana/web3.js / @solana/kit** (Solana)
- GitHub Actions (CI), Cloudflare/Vercel (hosting), basic analytics and error tracking

### On-ramp (integrate, don't build)
- Know how at least two providers work (e.g. MoonPay, Transak, Stripe's crypto on-ramp): KYC flow, fees, supported countries (UK, Ireland), which stablecoins and chains they support.

---

## 4. Programming languages

| Language | Level | Used for |
|---|---|---|
| **Rust** (Anchor) | MASTER | Solana programs |
| **Solidity** | MASTER (6 years already) | Ethereum contracts, paymasters |
| **TypeScript** | STRONG | App, scripts, keeper bot, tests |
| **SQL** | BASIC | Metrics and analytics |
| **Noir** or **Circom** | READ + SMALL EXAMPLES | ZK privacy (later; a hire builds the real thing) |
| **Lean 4** | OPTIONAL BONUS | Formally verifying the payout maths; a strong security signal if finished |

---

## 5. The eight vision items in detail

### 1. Fiat-to-crypto on-ramp (INTEGRATE)
- Know: KYC/AML, why a licensed partner holds the regulatory burden, fees, chargebacks.
- Do: compare 2–3 providers for UK + Ireland support, test one in sandbox mode.
- Investor answer: "Tenants pay by card or bank transfer through a licensed partner. UltraRentz never touches fiat."

### 2. Paymaster / gasless (MASTER: your edge)
- Ethereum: ERC-4337 paymasters, sponsorship policies, abuse limits, ERC-20 paymasters.
- Solana: the equivalent is a **fee payer**. The app or a relayer signs as fee payer so the user needs no SOL. (This also solves the pilot's test-funds problem.)
- Do: build gasless deposits in UltraRentz on both chains.
- Investor answer: "A tenant signs in and pays a deposit without ever buying a token."

### 3. ZK proofs for privacy (UNDERSTAND + HIRE)
- Know: what a ZK proof is, what it could hide (tenant identity, deposit amount, evidence), its cost and its audit risk.
- Do: one small Noir or Circom example; explain where it fits in the roadmap.
- Investor answer: "Privacy is on the roadmap after traction; we'll hire a ZK engineer for it."

### 4. Multisig (INTEGRATE)
- Do: move the Solana upgrade authority and treasury to a **Squads** multisig before real money; use **Safe** on Ethereum.
- Investor answer: "No single key can upgrade the program or move treasury funds."

### 5. DAO for disputes (MASTER: already built)
- Know: juror selection, bribery and collusion risks, quorum, appeal paths, how this sits alongside RTB/court rights.
- Do: juror staking or reputation, juror rewards, and an escalation path to the RTB in Ireland.
- Investor answer: "Disputes settle in days, the landlord carries the burden of proof, and tenants keep their legal rights."

### 6. Oracle (INTEGRATE)
- Know: when UltraRentz needs prices (e.g. a EUR deposit held in USDC), staleness checks, confidence intervals.
- Do: add a Pyth price check with a staleness limit.
- Investor answer: "We use Pyth with staleness and confidence checks; a bad price can't trigger a payout."

### 7. DeFi: one lending platform (MASTER)
- Solana: **Jupiter Lend** (already integrated; next: a mainnet-fork test with Surfpool).
- Ethereum: **Aave v3**.
- Know: how interest rates are set, withdrawal limits, what happens in a liquidity crunch, the protocol's audits and incident history.
- Investor answer: "Principal is only deployed to an audited lender, with exposure caps and an exit plan if withdrawals pause."

### 8. Web3 security (MASTER: most important)
- Do before real money:
  1. Threat model document (every actor, every attack)
  2. Fuzz + invariant tests in CI (e.g. "total paid out = vault balance")
  3. Public self-audit report and `SECURITY.md`
  4. An external audit (or a funded audit competition) before mainnet
  5. A bug bounty, monitoring and an incident plan
  6. Upgrade authority behind a multisig, plus a timelock
- Investor answer: "Here's our threat model, our test suite, our audit and our bug bounty."

---

## 6. Order of work to 27 January (learn by building UltraRentz)

| When | Build | You master |
|---|---|---|
| Now – 8 Dec | Pilot MVP + Eternal final | Anchor, Solana testing, shipping |
| Dec, weeks 2–3 | Gasless deposits (fee payer) + Squads multisig | Paymaster/fee payer, multisig |
| Dec, week 4 | Jupiter Lend mainnet-fork test + exposure caps | DeFi (one lender) |
| Jan, week 1 | Pyth price checks + threat model + fuzz tests | Oracles, security |
| Jan, week 2 | Self-audit report, SECURITY.md, bug bounty plan | Security |
| Jan, week 3 | On-ramp sandbox test; ZK one-pager | On-ramp, ZK basics |
| Jan, week 4 | Application, with traction numbers | Pitching |

**What investors will actually see:** a public repo with tests and a security report, a live app with users, letters of intent from letting agents, and a founder who answers every technical question without hesitating.
