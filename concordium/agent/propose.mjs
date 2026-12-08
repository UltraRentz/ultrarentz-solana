#!/usr/bin/env node
// Dry run of the AI step, with no blockchain: prints the proposal and the
// check-in hash the landlord needs to create the deposit contract.
//   node propose.mjs examples/checkin.json examples/checkout.json 750
import { readFileSync } from "node:fs";
import { makeProposal, sha256 } from "./proposal.mjs";

const [, , checkinPath, checkoutPath, depositArg] = process.argv;
if (!checkinPath || !checkoutPath || !depositArg) {
  console.error("Usage: node propose.mjs <checkin.json> <checkout.json> <deposit £>");
  process.exit(1);
}
const checkinRaw = readFileSync(checkinPath, "utf8");
const checkoutRaw = readFileSync(checkoutPath, "utf8");
const deposit = Number(depositArg);
const { proposal, proposalHash } = await makeProposal(checkinRaw, checkoutRaw, deposit);

console.log(`\nUltraRentz Deposit Agent: proposal for a simulated £${deposit} deposit\n`);
for (const d of proposal.deductions) console.log(`- ${d.item}: £${d.amount}. ${d.reason}`);
console.log(`\nBack to the tenant: £${proposal.tenant_share_ccd}`);
console.log(`To the landlord:    £${proposal.landlord_share_ccd}`);
console.log(`Model: ${proposal.model_version}`);
console.log(`Proposal hash: ${proposalHash}`);
console.log(`\nLandlord: create the deposit with these init parameters (deploy tool):`);
console.log(JSON.stringify({
  tenant: "<TENANT_ACCOUNT_ADDRESS>",
  agent: "<AGENT_ACCOUNT_ADDRESS>",
  deposit_amount: String(Math.round(deposit * 1_000_000)),
  checkin_hash: sha256(checkinRaw),
}, null, 2));
