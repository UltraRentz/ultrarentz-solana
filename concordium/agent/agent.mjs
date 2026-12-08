#!/usr/bin/env node
// UltraRentz Deposit Agent: the agent service.
//
// Runs on the landlord's (or letting agent's) machine with the Agent
// account's key file, exported from the Concordium Wallet for Web. It signs
// its own transactions. What it does, and only what the contract allows it:
//
//   1. Watches one deposit contract on Concordium testnet.
//   2. When the check-out report arrives, checks the check-in report matches
//      the hash on chain, then records the check-out report's hash.
//   3. Runs the AI comparison and posts its proposal (hash + model version).
//   4. Monitors the money: if the contract's balance ever differs from what
//      the deposit's status says it should hold, the agent PAUSES ITSELF.
//
// It can never pay anyone. Payouts need the landlord AND the tenant.
//
// Usage:
//   node agent.mjs --contract 12345 --key agent-key.export \
//     --checkin examples/checkin.json --checkout examples/checkout.json
//   Add --once to do one pass and exit.
//
// The key file stays on your machine. Never commit it or share it.

import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { credentials } from "@grpc/grpc-js";
import {
  AccountAddress, AccountTransactionType, CcdAmount, ContractAddress, Energy, Parameter,
  ReceiveName, TransactionExpiry, buildAccountSigner, parseWallet, signTransaction,
} from "@concordium/web-sdk";
import { ConcordiumGRPCNodeClient } from "@concordium/web-sdk/nodejs";
import { makeProposal, sha256 } from "./proposal.mjs";

const args = Object.fromEntries(
  process.argv.slice(2).reduce((acc, a, i, all) => (a.startsWith("--") ? [...acc, [a.slice(2), all[i + 1]?.startsWith("--") || all[i + 1] === undefined ? true : all[i + 1]]] : acc), [])
);
if (!args.contract || !args.key || !args.checkin) {
  console.error("Usage: node agent.mjs --contract <index> --key <agent-key.export> --checkin <file> [--checkout <file>] [--once]");
  process.exit(1);
}

const CONTRACT = "ultrarentz_deposit";
const INDEX = BigInt(args.contract);
const ADDRESS = ContractAddress.create(INDEX, 0);
const APP_URL = process.env.ULTRARENTZ_APP_URL || "https://ultrarentz.github.io/ultrarentz-solana/";
const EXPLORER = "https://testnet.ccdscan.io";
const client = new ConcordiumGRPCNodeClient(
  process.env.CCD_NODE || "grpc.testnet.concordium.com",
  Number(process.env.CCD_PORT || 20000),
  credentials.createSsl()
);

const wallet = parseWallet(readFileSync(args.key, "utf8"));
const signer = buildAccountSigner(wallet);
const me = AccountAddress.fromBase58(wallet.value.address);
const log = (...m) => console.log(new Date().toISOString().slice(11, 19), ...m);
const gbp = (micro) => `£${(Number(micro) / 1e6).toFixed(2)}`;

// --- Reading the contract (byte layout matches the Rust State struct) ---
const STATUSES = ["AwaitingDeposit", "Held", "Proposed", "Released", "Frozen"];
function decodeState(bytes) {
  let o = 0;
  const dv = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const raw = (n) => { const s = bytes.subarray(o, o + n); o += n; return s; };
  const u8 = () => bytes[o++];
  const u32 = () => { const v = dv.getUint32(o, true); o += 4; return v; };
  const u64 = () => { const v = dv.getBigUint64(o, true); o += 8; return v; };
  const addr = () => AccountAddress.fromBuffer(raw(32)).address;
  const hash = () => Buffer.from(raw(32)).toString("hex");
  const opt = (f) => (u8() === 1 ? f() : null);
  const str = () => Buffer.from(raw(u32())).toString("utf8");
  const s = { landlord: addr(), tenant: addr(), agent: addr(), depositMicro: u64(), status: STATUSES[u8()] };
  s.checkinHash = hash(); s.checkoutHash = opt(hash); s.proposalHash = opt(hash); s.modelVersion = opt(str);
  s.tenantShareMicro = u64(); s.landlordShareMicro = u64();
  s.landlordApproved = u8() === 1; s.tenantApproved = u8() === 1;
  const n = u32(); s.disputeEvidence = Array.from({ length: n }, () => ({ by: addr(), hash: hash() }));
  s.agentPaused = u8() === 1;
  return s;
}

async function readState() {
  const res = await client.invokeContract({ contract: ADDRESS, method: ReceiveName.fromString(`${CONTRACT}.view`) });
  if (res.tag !== "success" || !res.returnValue) throw new Error(`Can't read contract ${INDEX}`);
  const state = decodeState(new Uint8Array(res.returnValue.buffer));
  const info = await client.getInstanceInfo(ADDRESS);
  return { state, balanceMicro: info.amount.microCcdAmount };
}

// --- Sending a transaction signed by the agent's own key ---
async function send(entrypoint, paramBytes = new Uint8Array()) {
  const { nonce } = await client.getNextAccountNonce(me);
  const tx = {
    type: AccountTransactionType.Update,
    header: { sender: me, nonce, expiry: TransactionExpiry.futureMinutes(30) },
    payload: {
      amount: CcdAmount.zero(),
      address: ADDRESS,
      receiveName: ReceiveName.fromString(`${CONTRACT}.${entrypoint}`),
      message: Parameter.fromBuffer(paramBytes),
      maxContractExecutionEnergy: Energy.create(30000n),
    },
  };
  const signature = await signTransaction(tx, signer);
  const hash = await client.sendAccountTransaction(tx, signature);
  const h = hash.toString?.() ?? String(hash);
  log(`→ ${entrypoint} sent: ${EXPLORER}/?dcount=1&dentity=transaction&dhash=${h}`);
  const outcome = await client.waitForTransactionFinalization(hash, 180000);
  if (outcome.summary?.transactionType === "failed") throw new Error(`${entrypoint} rejected: ${JSON.stringify(outcome.summary.rejectReason)}`);
  log(`✓ ${entrypoint} finalised`);
}

const hashBytes = (hex) => Uint8Array.from(Buffer.from(hex, "hex"));
function proposeParam(tenantShareMicro, proposalHashHex, modelVersion) {
  const model = Buffer.from(modelVersion, "utf8");
  const b = Buffer.alloc(8 + 32 + 4 + model.length);
  b.writeBigUInt64LE(tenantShareMicro, 0);
  Buffer.from(proposalHashHex, "hex").copy(b, 8);
  b.writeUInt32LE(model.length, 40);
  model.copy(b, 44);
  return new Uint8Array(b);
}

// --- The agent's loop ---
async function step() {
  const { state: s, balanceMicro } = await readState();
  if (s.agent !== me.address) throw new Error(`This key is for ${me.address}, but the contract's agent is ${s.agent}.`);

  // Guardrail: does the contract hold exactly what its status says it should?
  const shouldHold = ["Held", "Proposed", "Frozen"].includes(s.status) ? s.depositMicro : 0n;
  if (balanceMicro !== shouldHold && !s.agentPaused) {
    log(`⚠ Money moved unexpectedly: contract holds ${gbp(balanceMicro)}, expected ${gbp(shouldHold)}. Pausing myself.`);
    await send("pauseAgent");
    return "paused";
  }
  if (s.agentPaused) {
    log("Paused. Only the landlord and the tenant together can switch me back on.");
    return "paused";
  }

  switch (s.status) {
    case "AwaitingDeposit":
      log(`Waiting for the tenant's ${gbp(s.depositMicro)} deposit.`);
      return "waiting";
    case "Held": {
      if (!args.checkout || !existsSync(args.checkout)) {
        log(`Deposit held (${gbp(balanceMicro)}). Waiting for the check-out report.`);
        return "waiting";
      }
      const checkinRaw = readFileSync(args.checkin, "utf8");
      if (sha256(checkinRaw) !== s.checkinHash) {
        log("✗ The check-in report doesn't match the hash agreed at move-in. Refusing to propose.");
        return "stopped";
      }
      const checkoutRaw = readFileSync(args.checkout, "utf8");
      if (!s.checkoutHash) {
        log("Check-out report received. Recording its hash on chain.");
        await send("recordCheckout", hashBytes(sha256(checkoutRaw)));
      }
      log("Comparing check-in and check-out reports…");
      const { proposal, proposalRaw, proposalHash } = await makeProposal(checkinRaw, checkoutRaw, Number(s.depositMicro) / 1e6);
      const file = `proposal-${INDEX}.json`;
      writeFileSync(file, proposalRaw);
      for (const d of proposal.deductions) log(`  - ${d.item}: £${d.amount}. ${d.reason}`);
      log(`  Back to tenant £${proposal.tenant_share_ccd}, to landlord £${proposal.landlord_share_ccd} (${proposal.model_version})`);
      await send("propose", proposeParam(BigInt(Math.round(proposal.tenant_share_ccd * 1e6)), proposalHash, proposal.model_version));
      const link = `${APP_URL}#agent?deposit=${INDEX}&p=${Buffer.from(proposalRaw).toString("base64url")}`;
      writeFileSync(`proposal-${INDEX}.link.txt`, link + "\n");
      log(`Proposal posted. Send this link to the landlord and tenant (also saved to proposal-${INDEX}.link.txt):\n${link}`);
      return "proposed";
    }
    case "Proposed":
      log(`Waiting for both humans. Landlord ${s.landlordApproved ? "approved" : "not yet"}, tenant ${s.tenantApproved ? "approved" : "not yet"}.`);
      return "waiting";
    case "Released":
      log("Deposit released. Nothing left for me to do.");
      return "done";
    case "Frozen":
      log(`Frozen: dispute recorded (${s.disputeEvidence.length} evidence item(s)). The humans settle it; I don't.`);
      return "done";
  }
}

log(`UltraRentz Deposit Agent ${me.address} watching contract ${INDEX} on Concordium testnet`);
while (true) {
  let r;
  try { r = await step(); } catch (e) { log("Error:", e.message ?? e); r = "error"; }
  if (args.once || r === "done" || r === "stopped") break;
  await new Promise((res) => setTimeout(res, 10000));
}
