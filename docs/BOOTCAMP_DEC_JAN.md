# UltraRentz Founder Bootcamp: 1 Dec 2026 → 27 Jan 2027

**Goal:** by 27 January, prove to Alliance, YC and other investors that Ben can build, secure and take UltraRentz to market. Every week ends with **public proof**: code, a test, a write-up or a demo that anyone can check.

**Companion doc:** `FOUNDER_MASTERY_PLAN.md` (what to master and why).

---

## The rules
1. **Learn by building UltraRentz.** No tutorials that don't end up in the product.
2. **Ship proof every week:** a merged feature, a passing test, a public post.
3. **Talk to users every week.** Traction and mastery are judged together.
4. **Friday quiz:** Claude asks 10 investor-style technical questions on that week's topic. Pass mark 8/10, or repeat the weak areas on Saturday.
5. **Sunday demo:** a 1-minute video or thread showing what you built. These become the application's evidence.
6. **Protect sleep around night shifts.** A missed day is moved, not doubled.

## Daily rhythm (about 3 hours on work days, 5–6 on days off)
| Block | Time | What |
|---|---|---|
| Read | 30 min | Official docs, or one real audit report / exploit post-mortem on the week's topic |
| Build | 2 h | The week's feature in UltraRentz (with Claude) |
| Explain | 30 min | Write it up: a tweet, a notes file, or a section of a doc |
| Sell (3×/week) | 30 min | Conversations with landlords, agents, universities, students |

---

## Week 1: 1–7 Dec · Ship the pilot + Eternal final
**Topics:** Anchor in depth, Solana accounts and PDAs, devnet operations.
- Mon–Tue: devnet upgrade, GitHub Pages live, test funds working, Week 3 video submitted
- Wed–Thu: pilot opens; feedback form and usage numbers live
- Fri–Sun: Eternal final submission (3-min pitch video, technical demo, pilot numbers)

**Learn:** be able to explain every account in `lib.rs` and every step of `settle` without notes.
**Proof:** live app link · Eternal final submitted · first pilot numbers.
**Sales:** first 20 conversations (all four groups).

## Week 2: 8–14 Dec · Web3 security I (most important)
**Topics:** threat modelling, Solana attack classes (missing signer/owner checks, PDA spoofing, account substitution, arithmetic, closing accounts, CPI risks), invariants.
- Write `THREAT_MODEL.md`: every actor, asset, attack and the defence that stops it
- Invariant tests: "vault paid out = vault balance", "principal never split", "tenant never defaulted when absent"
- Fuzz the program (Trident, or LiteSVM with randomised inputs); run all tests in GitHub Actions on every push
- Ethereum side: Foundry invariant tests for the Solidity DepositLock

**Read:** 3 real Solana exploit post-mortems (e.g. Wormhole, Cashio, Mango).
**Proof:** THREAT_MODEL.md · CI badge green · thread "How we stop 9 attacks on a deposit vault".
**Stretch (Lean 4):** formally prove the `compute_payout` rule "the four shares always add up to the yield".

## Week 3: 15–21 Dec · Gasless deposits (your account abstraction edge)
**Topics:** ERC-4337 (EntryPoint, bundlers, paymasters, smart accounts); Solana fee payers and relayers.
- Solana: a fee-payer relayer so tenants need no SOL (this also replaces the pilot's test-funds step)
- Ethereum: a verifying paymaster on a testnet (Base Sepolia) sponsoring a deposit, with abuse limits (per-wallet caps, rate limits)

**Read:** the ERC-4337 spec; one paymaster audit report.
**Proof:** video of a tenant paying a deposit on both chains without holding any gas token · blog post "Renters shouldn't need crypto to use crypto".

## Week 4: 22–28 Dec · Multisig + upgrade safety (Christmas week, lighter)
**Topics:** Squads (Solana), Safe (Ethereum), timelocks, key management.
- Move devnet upgrade authority and treasury to a Squads multisig (2-of-3)
- Do one program upgrade through the multisig and record it
- Safe + timelock on the Ethereum testnet deployment

**Proof:** the multisig upgrade transaction on the explorer · `SECURITY.md` section "Who controls what".

## Week 5: 29 Dec – 4 Jan · DeFi: master Jupiter Lend
**Topics:** how lending rates work, utilisation, withdrawal limits, bad debt, liquidity crunches.
- Mainnet-fork test of the real Jupiter Lend adapter with Surfpool: deposit, earn, withdraw, settle
- Add safety: an exposure cap per tenancy and in total, an admin pause, and "withdraw on demand before settle"
- `YIELD_RISK.md`: what happens if Jupiter pauses withdrawals, and the tenant's guarantee
- Ethereum side: read Aave v3 well enough to compare

**Proof:** fork test passing in CI · YIELD_RISK.md · thread "Where your deposit's yield comes from, and what could go wrong".

## Week 6: 5–11 Jan · Oracles + DAO hardening
**Topics:** Pyth price feeds, staleness and confidence checks; juror incentives and attacks.
- Pyth check for EUR/GBP-denominated deposits held in USDC, with a staleness limit
- Jury: juror staking or reputation, rewards, conflict-of-interest rules, an appeal step, and an escalation path to the RTB (Ireland)
- Tests for each new rule

**Proof:** tests passing · `DISPUTES.md` explaining the jury to landlords in plain English.
**Sales:** first letter of intent from a letting agent.

## Week 7: 12–18 Jan · Security II + on-ramp + ZK basics
**Topics:** audit process, bug bounties, KYC on-ramps, zero-knowledge basics.
- Public self-audit report (findings, severity, fixes) and a bug bounty policy
- Apply for an external audit or audit competition (quote and timeline to show investors)
- On-ramp: sandbox test with one licensed provider (card → USDC → deposit), UK and Ireland support checked
- ZK: one small Noir example (e.g. prove a deposit is at least €X without revealing the amount) and a one-page privacy roadmap

**Proof:** SELF_AUDIT.md · on-ramp sandbox video · ZK one-pager.

## Week 8: 19–27 Jan · Application week
- Mon–Tue: 1-page memo (problem, solution, traction, customer, market, team, ask)
- Wed: 3-minute video + deck, reusing the Eternal material
- Thu: mock investor Q&A, 100 questions (technical, security, regulation, market); Claude plays the investor
- Fri: final traction numbers, co-founder confirmed in writing
- **Sat 24 Jan: submit Alliance**, three days early. Same package adapted for YC and others.

---

## Targets by 27 January
| Area | Evidence |
|---|---|
| Traction | Pilot users, deposits locked, disputes settled, week-on-week growth |
| Paying customer | 2–3 letting agents on a letter of intent or a paid pilot |
| Team | At least one committed co-founder |
| Security | Threat model, CI fuzz/invariant tests, self-audit, multisig, audit plan |
| Gasless UX | Working on both chains |
| DeFi | Real Jupiter Lend tested on a mainnet fork, with risk limits |
| Oracle + DAO | Pyth checks; hardened jury with an appeal path |
| On-ramp + ZK | Sandbox demo; privacy roadmap |
| Public proof | 8 Sunday demos, 8+ threads, 4+ blog posts |

## Weekly checklist (copy each Sunday)
- [ ] Feature merged and tests green
- [ ] Friday quiz passed (8/10)
- [ ] Sunday demo posted
- [ ] Customer conversations this week: __
- [ ] Traction numbers updated
