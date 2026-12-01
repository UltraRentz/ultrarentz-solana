# UltraRentz: 30-day market validation plan
**1 → 30 December 2026**

**The question we're answering:** is there a real, painful problem that people will change their behaviour, and pay, to solve?
By 30 December we decide, using evidence: **go**, **change direction**, or **stop**.

Runs alongside `BOOTCAMP_DEC_JAN.md` (the technical side). This plan comes first: if nobody wants it, perfect code doesn't matter.

---

## 1. Hypotheses we're testing (with pass marks)

| # | We believe… | Pass if, by 30 Dec… |
|---|---|---|
| H1 | Tenants often get deposits back **late or short**, and it hurts | ≥ 40% of tenants interviewed had a late or short deposit in the last 3 years |
| H2 | Tenants will use a neutral vault **if no crypto knowledge is needed** | ≥ 30% of tenants who see the demo sign up for the pilot |
| H3 | Landlords will accept a deposit they can't hold, in return for a yield share and fast disputes | ≥ 20% of landlords say "yes, I'd try it on one tenancy" |
| H4 | Letting agents lose real staff time to deposit disputes **and will pay** to cut it | ≥ 3 agents sign a letter of intent or a paid pilot |
| H5 | Universities and housing providers see students (especially international) lose deposits | ≥ 1 institution agrees to an intro, survey or pilot |

**Stop or change direction if:** fewer than 20% of tenants report the pain (H1), **or** no letting agent will commit to anything (H4). Then we look at what people *did* complain about.

---

## 2. Speaking to customers daily

### Targets
| Group | Conversations | Where to find them |
|---|---|---|
| Tenants / students | 40 | Friends, Facebook housing groups, Reddit (r/ireland, r/LegalAdviceUK), student unions, Leeds in person |
| Landlords | 20 | Your property-sourcing network, landlord Facebook groups, local landlord associations |
| Letting agents | 25 | LinkedIn, Google Maps (Dublin, Cork, Galway, Leeds), phone calls |
| Universities / housing providers | 5 | Accommodation offices, students' unions, international student offices |
| **Total** | **90 (3 a day)** | |

### How to run each conversation (15 minutes)
**Rule: ask about the past, don't pitch.** People are polite about ideas and honest about what actually happened.

**Tenants / students**
1. Tell me about the last time you moved out. What happened with your deposit?
2. How long did it take to come back? Was anything deducted? Did you agree?
3. What did you do about it? (If nothing: why not?)
4. How did you pay the deposit on your next place while waiting?
5. *(Only at the end)* Show the 1-minute demo: "Would you try this on your next tenancy?" → pilot sign-up

**Landlords**
1. How do you handle deposits today? Which scheme, or do you hold them?
2. Tell me about your last deposit disagreement. How long did it take, and what did it cost you?
3. What would make you trust a system where neither side holds the money?
4. *(End)* "Would you try it on one tenancy?"

**Letting agents** (the paying customer)
1. How many tenancies do you manage? How many deposit disputes a year?
2. Who handles them, and how many hours does one take?
3. What do you use today, and what does it cost?
4. If disputes settled in days, with evidence on record, what would that be worth per tenancy?
5. *(End)* "Would you sign a letter of intent / run a paid pilot on 10 tenancies?"

**Universities / housing providers**
1. How often do students come to you about deposits?
2. Are international students affected differently?
3. *(End)* "Could we survey your students or run a small pilot?"

### Log every conversation the same day
Columns: date · name/role · group · country · pain (1–5) · story in one line · current solution · would try? (Y/N) · would pay? (Y/N/amount) · follow-up date.
Get consent to keep notes (GDPR): store names only if they agree.

---

## 3. Social media as a vehicle

| Channel | Frequency | Content |
|---|---|---|
| X / Twitter | Daily post ~9am; 1 thread a week ~18:00 | Problem facts, build updates, lessons from conversations (anonymised) |
| LinkedIn | 3 posts a week | Founder story, problem data, what agents and landlords are saying. **Your best channel for agents.** |
| Article / blog | 1 a week | Wk1 Ireland's uncommenced 2015 law · Wk2 What happens to £5.5bn of deposits · Wk3 What 50 renters told us · Wk4 Lessons from 30 days |
| YouTube | 1 a week | 1–3 min: Eternal videos, demo walkthrough, "how disputes work" |

**Every post ends with one ask:** "Lost a deposit? Tell me what happened", or "Letting agent? 15 minutes of your time?" Social media is for **finding conversations**, not likes.

**Compliance caution:** in the UK, promoting crypto products that promise returns to consumers is regulated (FCA financial promotion rules). Until we have legal advice: talk about the **problem** and the **research pilot (test tokens only)**, and never advertise "earn X% on your deposit".

---

## 4. Basic MVP: test and iterate fast

The MVP already exists (devnet app). This month it's a **testing tool**, not a product to perfect.

| Week | Ship | Measure |
|---|---|---|
| 1 | Public link, one-click test funds, feedback form | Visits → wallets connected → deposits paid |
| 2 | Fix the top 3 drop-off points from feedback | Completion rate up |
| 3 | Whatever agents ask for most (e.g. bulk tenancies, a dashboard) | Agent pilot sign-ups |
| 4 | Freeze; write up results | |

**Weekly loop:** Monday read all feedback → Tuesday pick ONE change → ship by Friday → Sunday measure.
**Numbers to track:** visits, sign-ups, deposits locked, releases, disputes, feedback scores, conversations held, letters of intent.

---

## 5. Business plan (built from evidence, not guesses)

| When | Write |
|---|---|
| Week 1 | **Lean Canvas** (1 page): problem, segments, value proposition, solution, channels, revenue, costs, key metrics, unfair advantage |
| Week 2–3 | Fill in the gaps with interview evidence: pricing, customer acquisition, competitors (deposit schemes, deposit-replacement insurance, other on-chain projects) |
| Week 4 | **Business plan v1** (~8 pages): problem + evidence · solution · market size (Ireland → students → England) · business model + pricing · go-to-market (agents first) · competition · team + hiring · regulation plan · 12-month milestones · funding ask |

This becomes the backbone of the Alliance application.

---

## 6. Mission statement (draft now, test this week)

Pick one, or tell me what feels wrong:
- **A.** "Every renter gets their deposit back: on time, in full, and fairly decided."
- **B.** "Make rent deposits work for renters, not against them."
- **C.** "A deposit should be a promise, not a hostage."

**Test:** say it at the end of five conversations, and keep the one people repeat back to you.

---

## 7. Identifying the first paying customers

**Who pays:** letting agents (per-tenancy fee), and the yield share as extra.
**Ideal first customer:** an independent Irish letting agent with 50–500 tenancies, frequent deposit disputes, and staff who already hate handling them.

| Step | When |
|---|---|
| List 50 target agents (Dublin, Cork, Galway first; Leeds as the England test) | Week 1 |
| Contact 25, hold 15 conversations | Weeks 1–2 |
| Test 3 price points per tenancy (low / middle / high); see who flinches | Weeks 2–3 |
| Ask the 5 warmest for a letter of intent or a paid pilot on 10 tenancies | Week 3 |
| Target: **3 committed agents** by 30 Dec | Week 4 |

A letter of intent should state: number of tenancies, start date, the price they'd pay, and what would make them stop.

---

## Week-by-week summary

| Week | Dates | Customers | Content | MVP | Plan |
|---|---|---|---|---|---|
| 1 | 1–7 Dec | 20 conversations; list 50 agents | Daily tweets, 3 LinkedIn, article 1, Eternal video | Pilot live; Eternal final | Mission draft; Lean Canvas |
| 2 | 8–14 Dec | 25 conversations | + article 2, YouTube demo | Fix top 3 drop-offs | Pricing hypotheses |
| 3 | 15–21 Dec | 25 conversations; ask for letters of intent | + article 3 "What renters told us" | Top agent request | Competitors, go-to-market |
| 4 | 22–30 Dec | 20 conversations (lighter over Christmas); close letters of intent | + article 4 "30 days" | Freeze, write up results | **Business plan v1; go / change / stop decision** |

## Daily routine (about 2 hours, around shifts)
- 3 conversations (≈ 45 min, plus logging)
- 1 post (15 min, drafted by Claude in your tweet format)
- 30 min MVP or bootcamp work
- 10 min: update the tracker
