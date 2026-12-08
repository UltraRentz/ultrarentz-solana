// The AI step of the UltraRentz Deposit Agent: compare check-in and check-out
// inventories and propose a split, with a plain-English reason per deduction.
// The agent RECOMMENDS; the landlord and tenant DECIDE (enforced by the contract).
import { createHash } from "node:crypto";

export const sha256 = (s) => createHash("sha256").update(s).digest("hex");
export const PROMPT_VERSION = "deposit-prompt-v1";
const MODEL = process.env.ULTRARENTZ_MODEL || "claude-sonnet-5-5";

function prompt(checkinRaw, checkoutRaw, depositCcd) {
  return `You are the UltraRentz Deposit Agent. You RECOMMEND; the landlord and tenant DECIDE.
Compare the check-in and check-out inventories for a UK tenancy.
Rules:
- Deduct only for damage or loss beyond fair wear and tear, judged against the check-in condition.
- Never deduct for normal wear and tear or for items in the same condition.
- Every deduction needs a short plain-English reason a tenant would understand.
- Amounts are in pounds (simulated). Total deductions can never exceed the deposit of ${depositCcd}.
Return ONLY JSON: {"deductions":[{"item":string,"amount":number,"reason":string}],"summary":string}

CHECK-IN:
${checkinRaw}

CHECK-OUT:
${checkoutRaw}`;
}

async function withClaude(checkinRaw, checkoutRaw, depositCcd) {
  const res = await fetch("https://api.anthropic.com/v1/messages", {
    method: "POST",
    headers: {
      "content-type": "application/json",
      "x-api-key": process.env.ANTHROPIC_API_KEY,
      "anthropic-version": "2023-06-01",
    },
    body: JSON.stringify({ model: MODEL, max_tokens: 1000, messages: [{ role: "user", content: prompt(checkinRaw, checkoutRaw, depositCcd) }] }),
  });
  if (!res.ok) throw new Error(`Claude API error ${res.status}: ${await res.text()}`);
  const data = await res.json();
  const text = data.content.map((c) => c.text || "").join("");
  const json = JSON.parse(text.slice(text.indexOf("{"), text.lastIndexOf("}") + 1));
  return { ...json, model: `${MODEL}/${PROMPT_VERSION}` };
}

// Free fallback so the demo always works: flags changed items with damage words.
function withRules(checkin, checkout, depositCcd) {
  const DAMAGE = { stain: 0.06, broken: 0.04, "not working": 0.04, marks: 0.03, missing: 0.08, burn: 0.1, hole: 0.08 };
  const before = Object.fromEntries(checkin.items.map((i) => [i.item, i.condition]));
  const deductions = [];
  for (const { item, condition } of checkout.items) {
    const was = before[item] ?? "not listed at check-in";
    if (was === condition) continue;
    const hit = Object.keys(DAMAGE).find((w) => condition.toLowerCase().includes(w));
    if (!hit) continue;
    deductions.push({
      item,
      amount: Math.round(DAMAGE[hit] * depositCcd * 100) / 100,
      reason: `At check-in: "${was}". At check-out: "${condition}". This is beyond fair wear and tear.`,
    });
  }
  return {
    deductions,
    summary: deductions.length
      ? `${deductions.length} item(s) changed beyond fair wear and tear.`
      : "No damage beyond fair wear and tear. Full deposit returned.",
    model: `rules/${PROMPT_VERSION}`,
  };
}

/** Returns { proposal, proposalRaw, proposalHash, tenantShareCcd }. */
export async function makeProposal(checkinRaw, checkoutRaw, depositCcd) {
  const checkin = JSON.parse(checkinRaw);
  const checkout = JSON.parse(checkoutRaw);
  const ai = process.env.ANTHROPIC_API_KEY
    ? await withClaude(checkinRaw, checkoutRaw, depositCcd)
    : withRules(checkin, checkout, depositCcd);
  // Same guardrail as the contract: deductions can never exceed the deposit.
  const total = Math.min(depositCcd, ai.deductions.reduce((s, d) => s + Number(d.amount || 0), 0));
  const tenantShareCcd = Math.round((depositCcd - total) * 100) / 100;
  const proposal = {
    property: checkout.property,
    deposit_ccd: depositCcd,
    deductions: ai.deductions,
    total_deductions_ccd: Math.round(total * 100) / 100,
    tenant_share_ccd: tenantShareCcd,
    landlord_share_ccd: Math.round(total * 100) / 100,
    summary: ai.summary,
    model_version: ai.model,
    checkin_hash: sha256(checkinRaw),
    checkout_hash: sha256(checkoutRaw),
    note: "The AI recommends; the landlord and tenant decide. Nothing is paid until both approve.",
  };
  const proposalRaw = JSON.stringify(proposal, null, 2);
  return { proposal, proposalRaw, proposalHash: sha256(proposalRaw), tenantShareCcd };
}
