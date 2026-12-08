// "Deposit Agent (Concordium)" tab: the accountable AI Deposit Agent.
// The tenant pays a simulated deposit into a Concordium contract; the agent
// proposes a split with reasons; the landlord and tenant approve or object.
import { detectConcordiumProvider } from "@concordium/browser-wallet-api-helpers";
import { useCallback, useEffect, useMemo, useState } from "react";
import {
  DepositState, Proposal, callContract, contractLink, fetchDeposit, gbp, micro, sha256Hex, short, txLink, waitFor,
} from "../lib/concordium";

type Role = "tenant" | "landlord" | "agent" | "viewer";
type Step = { label: string; done: boolean; detail?: string };

function readRoute() {
  const q = new URLSearchParams(location.hash.split("?")[1] ?? "");
  return { deposit: q.get("deposit") ?? "", p: q.get("p") };
}
function fromBase64Url(s: string) {
  const b = atob(s.replace(/-/g, "+").replace(/_/g, "/"));
  return new TextDecoder().decode(Uint8Array.from(b, (c) => c.charCodeAt(0)));
}

export default function ConcordiumAgentView() {
  const route = useMemo(readRoute, []);
  const [wallet, setWallet] = useState<any>(null);
  const [account, setAccount] = useState<string | null>(null);
  const [index, setIndex] = useState(route.deposit);
  const [state, setState] = useState<DepositState | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [txs, setTxs] = useState<{ label: string; hash: string }[]>([]);
  const [proposalRaw, setProposalRaw] = useState<string | null>(route.p ? fromBase64Url(route.p) : null);
  const [proposalOk, setProposalOk] = useState<boolean | null>(null);
  const [objectNote, setObjectNote] = useState("");
  const [settleGbp, setSettleGbp] = useState("");

  const connect = async () => {
    try {
      const provider = await detectConcordiumProvider(3000);
      const accounts = await provider.requestAccounts();
      setWallet(provider);
      setAccount(accounts[0] ?? null);
      provider.on?.("accountChanged", (a: string) => setAccount(a));
    } catch {
      setError("Concordium Wallet for Web not found. Install it in Chrome, then reload this page.");
    }
  };

  const load = useCallback(async () => {
    if (!index) return;
    try {
      setState(await fetchDeposit(BigInt(index)));
      setError(null);
    } catch (e: any) {
      setError(e.message ?? String(e));
    }
  }, [index]);

  useEffect(() => {
    load();
    const id = setInterval(load, 8000);
    return () => clearInterval(id);
  }, [load]);

  // The full proposal stays off chain. Check it against the hash the agent recorded on chain.
  useEffect(() => {
    if (!proposalRaw || !state?.proposalHash) { setProposalOk(null); return; }
    sha256Hex(proposalRaw).then((h) => setProposalOk(h === state.proposalHash));
  }, [proposalRaw, state?.proposalHash]);

  const proposal: Proposal | null = useMemo(() => {
    try { return proposalRaw ? JSON.parse(proposalRaw) : null; } catch { return null; }
  }, [proposalRaw]);

  const role: Role = !state || !account ? "viewer"
    : account === state.tenant ? "tenant" : account === state.landlord ? "landlord" : account === state.agent ? "agent" : "viewer";

  const act = async (label: string, fn: () => Promise<string>) => {
    setBusy(label);
    setError(null);
    try {
      const hash = await fn();
      setTxs((t) => [{ label, hash }, ...t]);
      await waitFor(hash);
      await load();
    } catch (e: any) {
      setError(`${label} failed: ${e.message ?? e}`);
    } finally {
      setBusy(null);
    }
  };
  const call = (label: string, ep: Parameters<typeof callContract>[3], opts?: Parameters<typeof callContract>[4]) =>
    act(label, () => callContract(wallet, account!, BigInt(index), ep, opts));

  const steps: Step[] = state ? [
    { label: "Deposit created by the landlord", done: true, detail: `Check-in report ${state.checkinHash.slice(0, 10)}…` },
    { label: `Tenant paid ${gbp(state.depositMicro)}`, done: state.status !== "AwaitingDeposit" },
    { label: "Agent recorded the check-out report", done: !!state.checkoutHash, detail: state.checkoutHash ? `${state.checkoutHash.slice(0, 10)}…` : undefined },
    { label: "Agent proposed a split", done: !!state.proposalHash, detail: state.modelVersion ? `Model: ${state.modelVersion}` : undefined },
    { label: "Landlord approved", done: state.landlordApproved },
    { label: "Tenant approved", done: state.tenantApproved },
    state.status === "Frozen"
      ? { label: "Objection: funds frozen, dispute recorded", done: true, detail: `${state.disputeEvidence.length} evidence item(s)` }
      : { label: `Paid out: ${gbp(state.tenantShareMicro)} to tenant, ${gbp(state.landlordShareMicro)} to landlord`, done: state.status === "Released" },
  ] : [];

  const statusText: Record<string, string> = {
    AwaitingDeposit: "Waiting for the tenant's deposit",
    Held: "Deposit held safely in the contract",
    Proposed: "Proposal ready: waiting for both of you",
    Released: "Paid out",
    Frozen: "Frozen: in dispute",
  };

  return (
    <div className="max-w-5xl mx-auto space-y-6">
      <div className="bg-amber-50 border border-amber-300 text-amber-900 rounded-xl px-5 py-3 text-sm">
        <strong>Simulated deposit.</strong> Runs on Concordium testnet with test tokens shown as pounds (1 test CCD = £1). No real money moves.
      </div>

      <div className="bg-white dark:bg-gray-800 rounded-xl shadow-lg p-6 flex flex-wrap items-end gap-4">
        <label className="flex-1 min-w-[180px]">
          <span className="block text-sm text-gray-500 mb-1">Deposit contract number</span>
          <input value={index} onChange={(e) => setIndex(e.target.value.replace(/\D/g, ""))} placeholder="e.g. 12345"
            className="w-full rounded-lg border border-gray-300 px-3 py-2 dark:bg-gray-900 dark:border-gray-600" />
        </label>
        {account ? (
          <div className="text-sm">
            <div className="text-gray-500">Concordium account</div>
            <div className="font-mono">{short(account)} <span className="ml-2 px-2 py-0.5 rounded-full bg-primary/10 text-primary font-sans font-semibold capitalize">{role}</span></div>
          </div>
        ) : (
          <button onClick={connect} className="bg-primary text-white rounded-xl px-5 py-2.5 font-semibold">Connect Concordium wallet</button>
        )}
      </div>

      {error && <div className="bg-red-50 text-error rounded-xl p-4 text-sm">{error}</div>}

      {state && (
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
          <div className="lg:col-span-2 space-y-6">
            <div className="bg-white dark:bg-gray-800 rounded-xl shadow-lg p-6">
              <div className="flex items-center justify-between">
                <div>
                  <p className="text-sm text-gray-500">Deposit</p>
                  <p className="text-4xl font-bold text-gray-900 dark:text-white">{gbp(state.depositMicro)}</p>
                </div>
                <span className={`px-3 py-1 rounded-full text-sm font-semibold ${state.status === "Frozen" ? "bg-red-100 text-red-700" : state.status === "Released" ? "bg-green-100 text-green-700" : "bg-blue-100 text-blue-700"}`}>
                  {statusText[state.status]}
                </span>
              </div>
              <dl className="grid grid-cols-3 gap-3 mt-5 text-sm">
                <div><dt className="text-gray-500">Tenant</dt><dd className="font-mono">{short(state.tenant)}</dd></div>
                <div><dt className="text-gray-500">Landlord (agent's owner)</dt><dd className="font-mono">{short(state.landlord)}</dd></div>
                <div><dt className="text-gray-500">Deposit Agent</dt><dd className="font-mono">{short(state.agent)}{state.agentPaused && <span className="ml-1 text-red-600 font-sans">(paused)</span>}</dd></div>
              </dl>
              <p className="text-xs text-gray-500 mt-4">Every Concordium account is backed by a verified identity. The money sits in the contract, not with the landlord, the agent or UltraRentz.</p>

              {role === "tenant" && state.status === "AwaitingDeposit" && (
                <button disabled={!!busy} onClick={() => call("Pay deposit", "deposit", { amountMicro: state.depositMicro })}
                  className="mt-5 w-full bg-primary text-white rounded-xl py-3 font-semibold disabled:opacity-50">
                  Pay {gbp(state.depositMicro)} deposit
                </button>
              )}
            </div>

            {state.proposalHash && (
              <div className="bg-white dark:bg-gray-800 rounded-xl shadow-lg p-6">
                <h3 className="text-lg font-semibold text-gray-900 dark:text-white">The agent's proposal</h3>
                <p className="text-2xl font-bold mt-2">
                  <span className="text-green-600">{gbp(state.tenantShareMicro)}</span> back to the tenant ·{" "}
                  <span className="text-gray-700 dark:text-gray-300">{gbp(state.landlordShareMicro)}</span> to the landlord
                </p>
                {proposal ? (
                  <>
                    <ul className="mt-4 space-y-3">
                      {proposal.deductions.map((d) => (
                        <li key={d.item} className="border-l-4 border-amber-400 pl-3">
                          <div className="font-semibold">{d.item}: £{d.amount}</div>
                          <div className="text-sm text-gray-600 dark:text-gray-400">{d.reason}</div>
                        </li>
                      ))}
                      {proposal.deductions.length === 0 && <li className="text-sm">No deductions. Full deposit back.</li>}
                    </ul>
                    <p className={`text-xs mt-4 ${proposalOk ? "text-green-700" : "text-red-600"}`}>
                      {proposalOk === null ? "Checking…" : proposalOk ? "✓ This proposal matches the hash the agent recorded on chain. It hasn't been changed." : "✗ This proposal does NOT match the hash on chain. Don't rely on it."}
                    </p>
                  </>
                ) : (
                  <label className="block mt-4 text-sm">
                    <span className="text-gray-500">Paste the proposal the agent sent you, or open the agent's link:</span>
                    <textarea rows={3} className="w-full mt-1 rounded-lg border border-gray-300 p-2 font-mono text-xs dark:bg-gray-900" onChange={(e) => setProposalRaw(e.target.value)} />
                  </label>
                )}
                <p className="text-xs text-gray-500 mt-2">The AI recommends; you decide. Nothing is paid until the landlord and the tenant both approve.</p>

                {(role === "tenant" || role === "landlord") && state.status === "Proposed" && (
                  <div className="mt-5 space-y-3">
                    {(role === "tenant" ? state.tenantApproved : state.landlordApproved) ? (
                      <p className="text-sm text-green-700">You've approved. Waiting for the other side.</p>
                    ) : (
                      <button disabled={!!busy} onClick={() => call("Approve", "approve")} className="w-full bg-secondary text-white rounded-xl py-3 font-semibold disabled:opacity-50">Approve this split</button>
                    )}
                    <div className="flex gap-2">
                      <input value={objectNote} onChange={(e) => setObjectNote(e.target.value)} placeholder="Why you object (stays private: only its fingerprint goes on chain)"
                        className="flex-1 rounded-lg border border-gray-300 px-3 py-2 text-sm dark:bg-gray-900" />
                      <button disabled={!!busy || !objectNote} onClick={async () => call("Object", "object", { hashHex: await sha256Hex(objectNote) })}
                        className="bg-error text-white rounded-xl px-4 font-semibold disabled:opacity-50">Object</button>
                    </div>
                  </div>
                )}
              </div>
            )}

            {state.status === "Frozen" && (role === "tenant" || role === "landlord") && (
              <div className="bg-white dark:bg-gray-800 rounded-xl shadow-lg p-6">
                <h3 className="text-lg font-semibold">Settle the dispute</h3>
                <p className="text-sm text-gray-600 dark:text-gray-400 mt-1">
                  When you've agreed (yourselves, or through your deposit scheme's ruling), both enter the same amount for the tenant. The contract pays out only when both match.
                </p>
                <p className="text-sm mt-2">Landlord offered: {gbp(state.landlordSettlementMicro)} · Tenant offered: {gbp(state.tenantSettlementMicro)}</p>
                <div className="flex gap-2 mt-3">
                  <input value={settleGbp} onChange={(e) => setSettleGbp(e.target.value)} placeholder="£ back to the tenant" className="flex-1 rounded-lg border border-gray-300 px-3 py-2 dark:bg-gray-900" />
                  <button disabled={!!busy || !settleGbp} onClick={() => call("Settle", "settle", { settleMicro: micro(Number(settleGbp)) })}
                    className="bg-primary text-white rounded-xl px-4 font-semibold disabled:opacity-50">Submit</button>
                </div>
              </div>
            )}

            {(role === "tenant" || role === "landlord") && state.status !== "Released" && (
              <div className="text-sm text-gray-500 flex flex-wrap gap-3 items-center">
                {state.agentPaused ? (
                  <>
                    <span>The agent is paused. It can only be switched back on by both of you.</span>
                    <button disabled={!!busy || (role === "tenant" ? state.tenantUnpauseVote : state.landlordUnpauseVote)} onClick={() => call("Vote to switch the agent back on", "voteUnpause")} className="underline disabled:opacity-50">Vote to switch it back on</button>
                  </>
                ) : (
                  <button disabled={!!busy} onClick={() => call("Pause the agent", "pauseAgent")} className="underline">Pause the agent</button>
                )}
              </div>
            )}
          </div>

          <div className="bg-white dark:bg-gray-800 rounded-xl shadow-lg p-6 h-fit">
            <h3 className="text-lg font-semibold mb-4">Timeline</h3>
            <ol className="space-y-3">
              {steps.map((s) => (
                <li key={s.label} className={`flex gap-3 text-sm ${s.done ? "" : "opacity-40"}`}>
                  <span>{s.done ? "✅" : "⏳"}</span>
                  <span>{s.label}{s.detail && <span className="block text-xs text-gray-500 font-mono">{s.detail}</span>}</span>
                </li>
              ))}
            </ol>
            {txs.length > 0 && (
              <div className="mt-5 space-y-1 text-xs">
                <p className="text-gray-500">Your transactions this session</p>
                {txs.map((t) => (
                  <a key={t.hash} href={txLink(t.hash)} target="_blank" rel="noreferrer" className="block text-primary underline">{t.label}: {t.hash.slice(0, 12)}…</a>
                ))}
              </div>
            )}
            <a href={contractLink(BigInt(index))} target="_blank" rel="noreferrer" className="block mt-5 text-sm text-primary underline">
              Full audit trail on CCDExplorer →
            </a>
          </div>
        </div>
      )}

      {busy && <div className="fixed bottom-6 right-6 rounded-xl bg-primary text-white px-5 py-4 text-sm shadow-custom">{busy}… confirm in your wallet</div>}
    </div>
  );
}
