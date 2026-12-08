# UltraRentz Deposit Agent: 3-minute demo video

Record each scene on its own, then join them. Screen recording plus your voice. On Ubuntu, GNOME's built-in recorder (Ctrl+Shift+Alt+R) or OBS (free) both work.

**Before recording:** create two fresh £750 deposits (A for the approval run, B for the objection run). Have open: the app's Deposit Agent tab, a terminal in `concordium/agent`, the wallet extension, and CCDExplorer.

| Time | On screen | Say |
| --- | --- | --- |
| 0:00–0:20 | You to camera, or a title slide | "Renters lose millions to fake landlords, hand their passport to everyone, and wait weeks to learn why their deposit was cut. Now AI agents are starting to make those calls. So who answers for them?" |
| 0:20–0:40 | Wallet with Landlord, Tenant, Agent accounts; the app showing the three parties | "This is UltraRentz Deposit Agent on Concordium. Every account is backed by a verified identity, with no personal data on chain. The agent's account was opened from the landlord's identity, so everything it does traces back to a real, accountable person." |
| 0:40–1:00 | App, deposit A, wallet on Tenant: click **Pay £750 deposit**, confirm | "The tenant pays a simulated £750 deposit. It goes into the contract, not to the landlord, and not to us." |
| 1:00–1:30 | Terminal: `node agent.mjs --contract A … --checkout examples/checkout.json` running | "At move-out, the agent takes over on its own. It checks the check-in report matches what was agreed at move-in, records the check-out report, and compares the two." |
| 1:30–2:00 | Open the agent's link: the proposal with reasons and the green "matches the hash on chain" line | "It proposes £652.50 back to the tenant, with a plain-English reason for each deduction. The full proposal stays off chain; its fingerprint is on chain, so nobody can change it afterwards. And notice: the agent can't pay anyone." |
| 2:00–2:20 | Wallet on Landlord: **Approve**. Switch to Tenant: **Approve**. Timeline turns green | "The AI recommends; the humans decide. Only when both approve does the contract pay out, instantly." |
| 2:20–2:40 | Deposit B: Tenant types a reason and clicks **Object**. Status turns red: Frozen | "If either side disagrees, the funds freeze and the dispute is recorded. They only move again when both agree a settlement." |
| 2:40–3:00 | CCDExplorer showing the contract's transactions | "Every step is on Concordium: a full audit trail from the agent's decision back to its accountable owner. Next: trials with landlords across the UK, alongside an approved deposit protection scheme. Private for tenants. Accountable for agents." |

Upload to YouTube as **Unlisted** (not Private), so judges can open it.
