// Concordium side of UltraRentz: the accountable Deposit Agent.
//
// The deposit contract (concordium/contract) holds one tenancy deposit. The
// agent proposes; the landlord and tenant decide. This file reads the
// contract's state and builds the transactions the Concordium Wallet for Web
// signs. Byte layouts match the Rust contract (checked by test vectors).
import {
  AccountAddress,
  AccountTransactionType,
  CcdAmount,
  ConcordiumGRPCWebClient,
  ContractAddress,
  Energy,
  ReceiveName,
} from "@concordium/web-sdk";

export const CONTRACT_NAME = "ultrarentz_deposit";
export const CCD_NODE = import.meta.env?.VITE_CCD_NODE ?? "https://grpc.testnet.concordium.com";
export const CCD_PORT = Number(import.meta.env?.VITE_CCD_PORT ?? 20000);
export const EXPLORER = "https://testnet.ccdscan.io";
/** Simulated deposit: 1 test CCD is shown as £1. No real money. */
export const GBP_PER_CCD = 1;

export const ccdClient = () => new ConcordiumGRPCWebClient(CCD_NODE, CCD_PORT, { timeout: 15000 });

export type DepositStatus = "AwaitingDeposit" | "Held" | "Proposed" | "Released" | "Frozen";
const STATUSES: DepositStatus[] = ["AwaitingDeposit", "Held", "Proposed", "Released", "Frozen"];

export interface DepositState {
  landlord: string;
  tenant: string;
  agent: string;
  depositMicro: bigint;
  status: DepositStatus;
  checkinHash: string;
  checkoutHash: string | null;
  proposalHash: string | null;
  modelVersion: string | null;
  tenantShareMicro: bigint;
  landlordShareMicro: bigint;
  landlordApproved: boolean;
  tenantApproved: boolean;
  disputeEvidence: { by: string; hash: string }[];
  agentPaused: boolean;
  landlordUnpauseVote: boolean;
  tenantUnpauseVote: boolean;
  landlordSettlementMicro: bigint | null;
  tenantSettlementMicro: bigint | null;
}

const hex = (b: Uint8Array) => Array.from(b, (x) => x.toString(16).padStart(2, "0")).join("");

/** Decode the bytes returned by the contract's `view` entrypoint. */
export function decodeState(bytes: Uint8Array): DepositState {
  let o = 0;
  const dv = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const u8 = () => bytes[o++];
  const u32 = () => { const v = dv.getUint32(o, true); o += 4; return v; };
  const u64 = () => { const v = dv.getBigUint64(o, true); o += 8; return v; };
  const raw = (n: number) => { const s = bytes.slice(o, o + n); o += n; return s; };
  const addr = () => AccountAddress.fromBuffer(raw(32)).address;
  const hash = () => hex(raw(32));
  const bool = () => u8() === 1;
  const opt = <T,>(f: () => T): T | null => (u8() === 1 ? f() : null);
  const str = () => new TextDecoder().decode(raw(u32()));

  const landlord = addr(), tenant = addr(), agent = addr();
  const depositMicro = u64();
  const status = STATUSES[u8()];
  const checkinHash = hash();
  const checkoutHash = opt(hash);
  const proposalHash = opt(hash);
  const modelVersion = opt(str);
  const tenantShareMicro = u64(), landlordShareMicro = u64();
  const landlordApproved = bool(), tenantApproved = bool();
  const n = u32();
  const disputeEvidence = Array.from({ length: n }, () => ({ by: addr(), hash: hash() }));
  const agentPaused = bool(), landlordUnpauseVote = bool(), tenantUnpauseVote = bool();
  const landlordSettlementMicro = opt(u64), tenantSettlementMicro = opt(u64);
  return {
    landlord, tenant, agent, depositMicro, status, checkinHash, checkoutHash, proposalHash, modelVersion,
    tenantShareMicro, landlordShareMicro, landlordApproved, tenantApproved, disputeEvidence,
    agentPaused, landlordUnpauseVote, tenantUnpauseVote, landlordSettlementMicro, tenantSettlementMicro,
  };
}

export async function fetchDeposit(index: bigint): Promise<DepositState> {
  const res = await ccdClient().invokeContract({
    contract: ContractAddress.create(index, 0),
    method: ReceiveName.fromString(`${CONTRACT_NAME}.view`),
  });
  if (res.tag !== "success" || !res.returnValue) throw new Error("Couldn't read this deposit. Check the contract number.");
  return decodeState(new Uint8Array(res.returnValue.buffer));
}

/** Parameter schemas for the wallet (base64 type schemas). */
// Type tags from Concordium's schema format: ByteArray = 0x1e, Amount = 0x0a.
const b64 = (b: number[]) => btoa(String.fromCharCode(...b));
export const HASH_SCHEMA = { type: "parameter" as const, value: b64([0x1e, 32, 0, 0, 0]) };
export const AMOUNT_SCHEMA = { type: "parameter" as const, value: b64([0x0a]) };

export type Entrypoint = "deposit" | "approve" | "object" | "settle" | "pauseAgent" | "voteUnpause";

/** Ask the Concordium Wallet for Web to sign and send a call to the deposit contract. */
export async function callContract(
  wallet: any,
  account: string,
  index: bigint,
  entrypoint: Entrypoint,
  opts: { amountMicro?: bigint; hashHex?: string; settleMicro?: bigint } = {}
): Promise<string> {
  const payload = {
    amount: CcdAmount.fromMicroCcd(opts.amountMicro ?? 0n),
    address: ContractAddress.create(index, 0),
    receiveName: ReceiveName.fromString(`${CONTRACT_NAME}.${entrypoint}`),
    maxContractExecutionEnergy: Energy.create(30000n),
  };
  if (opts.hashHex) return wallet.sendTransaction(account, AccountTransactionType.Update, payload, opts.hashHex, HASH_SCHEMA);
  if (opts.settleMicro !== undefined)
    return wallet.sendTransaction(account, AccountTransactionType.Update, payload, opts.settleMicro.toString(), AMOUNT_SCHEMA);
  return wallet.sendTransaction(account, AccountTransactionType.Update, payload);
}

export async function waitFor(txHash: string) {
  const { TransactionHash } = await import("@concordium/web-sdk");
  const summary: any = await ccdClient().waitForTransactionFinalization(TransactionHash.fromHexString(txHash), 120000);
  const outcome = summary?.summary;
  if (outcome?.transactionType === "failed" || outcome?.rejectReason) {
    throw new Error(`Rejected by the contract: ${outcome?.rejectReason?.tag ?? "unknown reason"}`);
  }
  return summary;
}

export async function sha256Hex(text: string): Promise<string> {
  const d = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text));
  return hex(new Uint8Array(d));
}

export const micro = (pounds: number) => BigInt(Math.round(pounds * 1_000_000));
export const gbp = (m: bigint | null | undefined) =>
  m === null || m === undefined ? "—" : `£${(Number(m) / 1_000_000 * GBP_PER_CCD).toLocaleString("en-GB", { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
export const short = (a: string) => `${a.slice(0, 6)}…${a.slice(-4)}`;
export const txLink = (h: string) => `${EXPLORER}/?dcount=1&dentity=transaction&dhash=${h}`;
export const contractLink = (i: bigint) => `${EXPLORER}/?dcount=1&dentity=contract&dcontractAddressIndex=${i}&dcontractAddressSubIndex=0`;

/** The AI proposal the agent publishes off chain (its hash is on chain). */
export interface Proposal {
  property: string;
  deposit_ccd: number;
  deductions: { item: string; amount: number; reason: string }[];
  total_deductions_ccd: number;
  tenant_share_ccd: number;
  landlord_share_ccd: number;
  summary: string;
  model_version: string;
  checkin_hash: string;
  checkout_hash: string;
  note: string;
}
