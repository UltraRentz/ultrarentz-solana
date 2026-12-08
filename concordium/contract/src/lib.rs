//! # UltraRentz Deposit Agent: deposit escrow contract
//!
//! One contract instance = one tenancy deposit.
//!
//! The rule this contract enforces: **the AI agent recommends; the humans
//! decide.** The agent can record the check-out report and propose a split,
//! but money only moves when the landlord AND the tenant both approve. If
//! either objects, the funds freeze and a dispute is recorded on chain.
//!
//! Guardrails (enforced here, not just logged):
//! - The deposit must be paid in full and by the named tenant.
//! - A proposal can never exceed the deposit.
//! - Nothing is released without both approvals.
//! - The agent can pause itself (or landlord/tenant can pause it). A pause
//!   only removes the agent's powers: landlord and tenant can still approve,
//!   object or settle, so a pause can never trap the tenant's money.
//! - Unpausing needs BOTH landlord and tenant, so the agent can't switch
//!   itself back on.
//! - A frozen deposit can still be released if landlord and tenant both
//!   submit the same settlement (e.g. after a scheme adjudication).
//!
//! Only hashes are stored on chain (inventory reports, AI proposal,
//! dispute evidence). No personal data.
//!
//! Structure: every rule lives in a plain function in [`rules`] that takes
//! the state and the caller and returns the events to log and the payments to
//! make. The entrypoints at the bottom only parse input, call the rule, pay and
//! log. That keeps every rule unit-testable without a blockchain.
//!
//! Built with concordium-std 11 for the `wasm32v1-none` target
//! (`cargo concordium build`, cargo-concordium 5).
#![cfg_attr(not(test), no_std)]
use concordium_std::*;

/// Where the tenancy deposit is in its life.
#[derive(Serialize, SchemaType, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    /// Contract created by the landlord, waiting for the tenant's deposit.
    AwaitingDeposit,
    /// Deposit held. Waiting for the move-out report and the AI proposal.
    Held,
    /// The agent proposed a split. Waiting for both approvals.
    Proposed,
    /// Funds paid out. Final.
    Released,
    /// Someone objected. Funds frozen, dispute recorded.
    Frozen,
}

/// The contract's state.
#[derive(Serialize, SchemaType, Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub landlord: AccountAddress,
    pub tenant: AccountAddress,
    /// The Deposit Agent's own account (opened by the landlord's identity).
    pub agent: AccountAddress,
    pub deposit_amount: Amount,
    pub status: Status,
    /// SHA-256 of the check-in inventory report.
    pub checkin_hash: HashSha2256,
    /// SHA-256 of the check-out inventory report.
    pub checkout_hash: Option<HashSha2256>,
    /// SHA-256 of the AI's full proposal (deductions + reasons), kept off chain.
    pub proposal_hash: Option<HashSha2256>,
    /// Which model and prompt version produced the proposal (accountability).
    pub model_version: Option<String>,
    pub tenant_share: Amount,
    pub landlord_share: Amount,
    pub landlord_approved: bool,
    pub tenant_approved: bool,
    /// Evidence hashes logged when someone objects.
    pub dispute_evidence: Vec<(AccountAddress, HashSha2256)>,
    /// When true, the agent cannot record reports or propose.
    pub agent_paused: bool,
    pub landlord_unpause_vote: bool,
    pub tenant_unpause_vote: bool,
    /// Settlement offers (tenant share) for a frozen deposit.
    pub landlord_settlement: Option<Amount>,
    pub tenant_settlement: Option<Amount>,
}

/// Parameters the landlord gives when creating the contract.
#[derive(Serialize, SchemaType)]
pub struct InitParams {
    pub tenant: AccountAddress,
    pub agent: AccountAddress,
    pub deposit_amount: Amount,
    pub checkin_hash: HashSha2256,
}

#[derive(Serialize, SchemaType)]
pub struct ProposeParams {
    /// How much goes back to the tenant. The rest goes to the landlord.
    pub tenant_share: Amount,
    pub proposal_hash: HashSha2256,
    pub model_version: String,
}

/// Every step is logged as an event, so the audit trail can be rebuilt from
/// CCDExplorer alone.
#[derive(Serialize, SchemaType, Debug, PartialEq, Eq)]
pub enum Event {
    Created { landlord: AccountAddress, tenant: AccountAddress, agent: AccountAddress, deposit_amount: Amount },
    Deposited { amount: Amount },
    CheckoutRecorded { checkout_hash: HashSha2256 },
    Proposed { tenant_share: Amount, landlord_share: Amount, proposal_hash: HashSha2256 },
    Approved { by: AccountAddress },
    Released { tenant_amount: Amount, landlord_amount: Amount },
    Objected { by: AccountAddress, evidence_hash: HashSha2256 },
    AgentPaused { by: AccountAddress },
    UnpauseVote { by: AccountAddress },
    AgentUnpaused,
    SettlementOffered { by: AccountAddress, tenant_share: Amount },
}

#[derive(Serialize, Debug, PartialEq, Eq, Reject, SchemaType)]
pub enum Error {
    #[from(ParseError)]
    ParseParams,
    LogFull,
    LogMalformed,
    /// Only an account (not a contract) can call this.
    NotAnAccount,
    NotTenant,
    NotAgent,
    /// Only the landlord or the tenant can do this.
    NotParty,
    WrongStatus,
    /// The deposit must be paid in full, in one go.
    WrongAmount,
    /// A proposal can never give out more than the deposit.
    ShareExceedsDeposit,
    /// The agent is paused.
    AgentPaused,
    NotPaused,
    /// The agent must record the check-out report before proposing.
    NoCheckoutReport,
    AlreadyVoted,
    TransferFailed,
}

impl From<LogError> for Error {
    fn from(le: LogError) -> Self {
        match le {
            LogError::Full => Error::LogFull,
            LogError::Malformed => Error::LogMalformed,
        }
    }
}

impl From<TransferError> for Error {
    fn from(_: TransferError) -> Self { Error::TransferFailed }
}

type ContractResult<A> = Result<A, Error>;

/// What a rule decided: events to log and payments to make.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub events: Vec<Event>,
    pub transfers: Vec<(AccountAddress, Amount)>,
}

impl Outcome {
    fn event(e: Event) -> Self { Outcome { events: vec![e], transfers: Vec::new() } }
}

/// The rules of the deposit. Pure functions: no blockchain needed to test them.
pub mod rules {
    use super::*;

    /// Is the caller the landlord or the tenant? Returns true for landlord.
    fn which_party(s: &State, who: AccountAddress) -> ContractResult<bool> {
        if who == s.landlord {
            Ok(true)
        } else if who == s.tenant {
            Ok(false)
        } else {
            Err(Error::NotParty)
        }
    }

    pub fn create(landlord: AccountAddress, p: InitParams) -> (State, Event) {
        let event = Event::Created { landlord, tenant: p.tenant, agent: p.agent, deposit_amount: p.deposit_amount };
        let state = State {
            landlord,
            tenant: p.tenant,
            agent: p.agent,
            deposit_amount: p.deposit_amount,
            status: Status::AwaitingDeposit,
            checkin_hash: p.checkin_hash,
            checkout_hash: None,
            proposal_hash: None,
            model_version: None,
            tenant_share: Amount::zero(),
            landlord_share: Amount::zero(),
            landlord_approved: false,
            tenant_approved: false,
            dispute_evidence: Vec::new(),
            agent_paused: false,
            landlord_unpause_vote: false,
            tenant_unpause_vote: false,
            landlord_settlement: None,
            tenant_settlement: None,
        };
        (state, event)
    }

    pub fn deposit(s: &mut State, who: AccountAddress, amount: Amount) -> ContractResult<Outcome> {
        ensure!(who == s.tenant, Error::NotTenant);
        ensure!(s.status == Status::AwaitingDeposit, Error::WrongStatus);
        ensure!(amount == s.deposit_amount, Error::WrongAmount);
        s.status = Status::Held;
        Ok(Outcome::event(Event::Deposited { amount }))
    }

    pub fn record_checkout(s: &mut State, who: AccountAddress, checkout_hash: HashSha2256) -> ContractResult<Outcome> {
        ensure!(who == s.agent, Error::NotAgent);
        ensure!(!s.agent_paused, Error::AgentPaused);
        ensure!(s.status == Status::Held, Error::WrongStatus);
        s.checkout_hash = Some(checkout_hash);
        Ok(Outcome::event(Event::CheckoutRecorded { checkout_hash }))
    }

    /// The agent proposes a split. It cannot move any money.
    pub fn propose(s: &mut State, who: AccountAddress, p: ProposeParams) -> ContractResult<Outcome> {
        ensure!(who == s.agent, Error::NotAgent);
        ensure!(!s.agent_paused, Error::AgentPaused);
        ensure!(s.status == Status::Held, Error::WrongStatus);
        ensure!(s.checkout_hash.is_some(), Error::NoCheckoutReport);
        ensure!(p.tenant_share <= s.deposit_amount, Error::ShareExceedsDeposit);
        let landlord_share = s.deposit_amount - p.tenant_share;
        s.tenant_share = p.tenant_share;
        s.landlord_share = landlord_share;
        s.proposal_hash = Some(p.proposal_hash);
        s.model_version = Some(p.model_version);
        s.landlord_approved = false;
        s.tenant_approved = false;
        s.status = Status::Proposed;
        Ok(Outcome::event(Event::Proposed { tenant_share: p.tenant_share, landlord_share, proposal_hash: p.proposal_hash }))
    }

    /// Mark the deposit released and say who gets paid what.
    fn release(s: &mut State, tenant_amount: Amount, out: &mut Outcome) {
        let landlord_amount = s.deposit_amount - tenant_amount;
        s.status = Status::Released;
        if tenant_amount > Amount::zero() {
            out.transfers.push((s.tenant, tenant_amount));
        }
        if landlord_amount > Amount::zero() {
            out.transfers.push((s.landlord, landlord_amount));
        }
        out.events.push(Event::Released { tenant_amount, landlord_amount });
    }

    /// Landlord or tenant approves. When both have, funds release.
    /// Works even if the agent is paused.
    pub fn approve(s: &mut State, who: AccountAddress) -> ContractResult<Outcome> {
        let is_landlord = which_party(s, who)?;
        ensure!(s.status == Status::Proposed, Error::WrongStatus);
        if is_landlord {
            s.landlord_approved = true;
        } else {
            s.tenant_approved = true;
        }
        let mut out = Outcome::event(Event::Approved { by: who });
        if s.landlord_approved && s.tenant_approved {
            let share = s.tenant_share;
            release(s, share, &mut out);
        }
        Ok(out)
    }

    /// Landlord or tenant objects. Funds freeze and the evidence hash is logged.
    pub fn object(s: &mut State, who: AccountAddress, evidence_hash: HashSha2256) -> ContractResult<Outcome> {
        which_party(s, who)?;
        ensure!(s.status == Status::Held || s.status == Status::Proposed, Error::WrongStatus);
        s.status = Status::Frozen;
        s.dispute_evidence.push((who, evidence_hash));
        Ok(Outcome::event(Event::Objected { by: who, evidence_hash }))
    }

    /// Release a frozen deposit when landlord and tenant both offer the same
    /// tenant share (for example after a deposit scheme's adjudication).
    pub fn settle(s: &mut State, who: AccountAddress, tenant_share: Amount) -> ContractResult<Outcome> {
        let is_landlord = which_party(s, who)?;
        ensure!(s.status == Status::Frozen, Error::WrongStatus);
        ensure!(tenant_share <= s.deposit_amount, Error::ShareExceedsDeposit);
        if is_landlord {
            s.landlord_settlement = Some(tenant_share);
        } else {
            s.tenant_settlement = Some(tenant_share);
        }
        let mut out = Outcome::event(Event::SettlementOffered { by: who, tenant_share });
        if s.landlord_settlement.is_some() && s.landlord_settlement == s.tenant_settlement {
            release(s, tenant_share, &mut out);
        }
        Ok(out)
    }

    /// Pause the agent. The agent can pause itself; landlord or tenant can too.
    pub fn pause_agent(s: &mut State, who: AccountAddress) -> ContractResult<Outcome> {
        ensure!(who == s.agent || who == s.landlord || who == s.tenant, Error::NotParty);
        s.agent_paused = true;
        s.landlord_unpause_vote = false;
        s.tenant_unpause_vote = false;
        Ok(Outcome::event(Event::AgentPaused { by: who }))
    }

    /// Landlord and tenant each vote to switch the agent back on. Needs both.
    pub fn vote_unpause(s: &mut State, who: AccountAddress) -> ContractResult<Outcome> {
        let is_landlord = which_party(s, who)?;
        ensure!(s.agent_paused, Error::NotPaused);
        if is_landlord {
            ensure!(!s.landlord_unpause_vote, Error::AlreadyVoted);
            s.landlord_unpause_vote = true;
        } else {
            ensure!(!s.tenant_unpause_vote, Error::AlreadyVoted);
            s.tenant_unpause_vote = true;
        }
        let mut out = Outcome::event(Event::UnpauseVote { by: who });
        if s.landlord_unpause_vote && s.tenant_unpause_vote {
            s.agent_paused = false;
            s.landlord_unpause_vote = false;
            s.tenant_unpause_vote = false;
            out.events.push(Event::AgentUnpaused);
        }
        Ok(out)
    }
}

// ---------------------------------------------------------------------------
// Entrypoints: parse input, apply the rule, pay, log.
// ---------------------------------------------------------------------------

fn sender_account(ctx: &ReceiveContext) -> ContractResult<AccountAddress> {
    match ctx.sender() {
        Address::Account(a) => Ok(a),
        Address::Contract(_) => Err(Error::NotAnAccount),
    }
}

/// Make the payments, then log the events.
fn apply(host: &mut Host<State>, logger: &mut Logger, out: Outcome) -> ContractResult<()> {
    for (to, amount) in out.transfers {
        host.invoke_transfer(&to, amount)?;
    }
    for e in out.events {
        logger.log(&e)?;
    }
    Ok(())
}

/// The landlord creates the contract for one tenancy.
#[init(contract = "ultrarentz_deposit", parameter = "InitParams", event = "Event", enable_logger)]
fn init(ctx: &InitContext, _state_builder: &mut StateBuilder, logger: &mut Logger) -> InitResult<State> {
    let params: InitParams = ctx.parameter_cursor().get()?;
    let (state, event) = rules::create(ctx.init_origin(), params);
    logger.log(&event)?;
    Ok(state)
}

/// The tenant pays the deposit, in full.
#[receive(contract = "ultrarentz_deposit", name = "deposit", payable, mutable, enable_logger, error = "Error")]
fn deposit(ctx: &ReceiveContext, host: &mut Host<State>, amount: Amount, logger: &mut Logger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let out = rules::deposit(host.state_mut(), who, amount)?;
    apply(host, logger, out)
}

/// The agent records the hash of the check-out report.
#[receive(contract = "ultrarentz_deposit", name = "recordCheckout", parameter = "HashSha2256", mutable, enable_logger, error = "Error")]
fn record_checkout(ctx: &ReceiveContext, host: &mut Host<State>, logger: &mut Logger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let hash: HashSha2256 = ctx.parameter_cursor().get()?;
    let out = rules::record_checkout(host.state_mut(), who, hash)?;
    apply(host, logger, out)
}

/// The agent proposes a split. It cannot move any money.
#[receive(contract = "ultrarentz_deposit", name = "propose", parameter = "ProposeParams", mutable, enable_logger, error = "Error")]
fn propose(ctx: &ReceiveContext, host: &mut Host<State>, logger: &mut Logger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let params: ProposeParams = ctx.parameter_cursor().get()?;
    let out = rules::propose(host.state_mut(), who, params)?;
    apply(host, logger, out)
}

/// Landlord or tenant approves. When both have, funds release.
#[receive(contract = "ultrarentz_deposit", name = "approve", mutable, enable_logger, error = "Error")]
fn approve(ctx: &ReceiveContext, host: &mut Host<State>, logger: &mut Logger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let out = rules::approve(host.state_mut(), who)?;
    apply(host, logger, out)
}

/// Landlord or tenant objects. Funds freeze and the evidence hash is logged.
#[receive(contract = "ultrarentz_deposit", name = "object", parameter = "HashSha2256", mutable, enable_logger, error = "Error")]
fn object(ctx: &ReceiveContext, host: &mut Host<State>, logger: &mut Logger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let hash: HashSha2256 = ctx.parameter_cursor().get()?;
    let out = rules::object(host.state_mut(), who, hash)?;
    apply(host, logger, out)
}

/// Release a frozen deposit when both offer the same tenant share.
#[receive(contract = "ultrarentz_deposit", name = "settle", parameter = "Amount", mutable, enable_logger, error = "Error")]
fn settle(ctx: &ReceiveContext, host: &mut Host<State>, logger: &mut Logger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let share: Amount = ctx.parameter_cursor().get()?;
    let out = rules::settle(host.state_mut(), who, share)?;
    apply(host, logger, out)
}

/// Pause the agent (the agent itself, the landlord or the tenant).
#[receive(contract = "ultrarentz_deposit", name = "pauseAgent", mutable, enable_logger, error = "Error")]
fn pause_agent(ctx: &ReceiveContext, host: &mut Host<State>, logger: &mut Logger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let out = rules::pause_agent(host.state_mut(), who)?;
    apply(host, logger, out)
}

/// Landlord and tenant each vote to switch the agent back on. Needs both.
#[receive(contract = "ultrarentz_deposit", name = "voteUnpause", mutable, enable_logger, error = "Error")]
fn vote_unpause(ctx: &ReceiveContext, host: &mut Host<State>, logger: &mut Logger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let out = rules::vote_unpause(host.state_mut(), who)?;
    apply(host, logger, out)
}

/// Read the full state (used by the app and the agent service).
#[receive(contract = "ultrarentz_deposit", name = "view", return_value = "State", error = "Error")]
fn view(_ctx: &ReceiveContext, host: &Host<State>) -> ContractResult<State> {
    Ok(host.state().clone())
}

#[cfg(test)]
mod tests {
    use super::rules::{approve, create, deposit, object, pause_agent, propose, record_checkout, settle, vote_unpause};
    use super::{AccountAddress, Amount, Error, HashSha2256, InitParams, ProposeParams, State, Status, to_bytes};

    const LANDLORD: AccountAddress = AccountAddress([1u8; 32]);
    const TENANT: AccountAddress = AccountAddress([2u8; 32]);
    const AGENT: AccountAddress = AccountAddress([3u8; 32]);
    const STRANGER: AccountAddress = AccountAddress([9u8; 32]);
    const DEPOSIT: Amount = Amount::from_micro_ccd(750_000_000);

    fn h(b: u8) -> HashSha2256 { HashSha2256([b; 32]) }
    fn ccd(x: u64) -> Amount { Amount::from_ccd(x) }

    fn setup() -> State {
        create(LANDLORD, InitParams { tenant: TENANT, agent: AGENT, deposit_amount: DEPOSIT, checkin_hash: h(1) }).0
    }
    fn funded() -> State {
        let mut s = setup();
        deposit(&mut s, TENANT, DEPOSIT).unwrap();
        s
    }
    fn proposed(tenant_share: Amount) -> State {
        let mut s = funded();
        record_checkout(&mut s, AGENT, h(2)).unwrap();
        propose(&mut s, AGENT, ProposeParams { tenant_share, proposal_hash: h(3), model_version: "rules/v1".into() }).unwrap();
        s
    }

    #[test]
    fn deposit_must_be_full_and_from_tenant() {
        let mut s = setup();
        assert_eq!(deposit(&mut s, STRANGER, DEPOSIT), Err(Error::NotTenant));
        assert_eq!(deposit(&mut s, TENANT, ccd(1)), Err(Error::WrongAmount));
        assert!(deposit(&mut s, TENANT, DEPOSIT).is_ok());
        assert_eq!(s.status, Status::Held);
        assert_eq!(deposit(&mut s, TENANT, DEPOSIT), Err(Error::WrongStatus));
    }

    #[test]
    fn agent_cannot_propose_more_than_deposit_or_without_report() {
        let mut s = funded();
        let p = || ProposeParams { tenant_share: DEPOSIT, proposal_hash: h(3), model_version: "v1".into() };
        assert_eq!(propose(&mut s, AGENT, p()), Err(Error::NoCheckoutReport));
        record_checkout(&mut s, AGENT, h(2)).unwrap();
        let too_much = ProposeParams { tenant_share: ccd(751), proposal_hash: h(3), model_version: "v1".into() };
        assert_eq!(propose(&mut s, AGENT, too_much), Err(Error::ShareExceedsDeposit));
        assert_eq!(propose(&mut s, LANDLORD, p()), Err(Error::NotAgent));
        assert!(propose(&mut s, AGENT, p()).is_ok());
    }

    #[test]
    fn agent_can_never_pay_anyone() {
        // Nothing the agent can call produces a payment.
        let mut s = funded();
        assert!(record_checkout(&mut s, AGENT, h(2)).unwrap().transfers.is_empty());
        let out = propose(&mut s, AGENT, ProposeParams { tenant_share: ccd(700), proposal_hash: h(3), model_version: "v1".into() }).unwrap();
        assert!(out.transfers.is_empty());
        assert_eq!(approve(&mut s, AGENT), Err(Error::NotParty));
        assert_eq!(settle(&mut s, AGENT, ccd(1)), Err(Error::NotParty));
    }

    #[test]
    fn release_needs_both_approvals() {
        let share = Amount::from_micro_ccd(652_500_000);
        let mut s = proposed(share);
        let first = approve(&mut s, LANDLORD).unwrap();
        assert!(first.transfers.is_empty());
        assert_eq!(s.status, Status::Proposed);
        let second = approve(&mut s, TENANT).unwrap();
        assert_eq!(s.status, Status::Released);
        assert_eq!(second.transfers, vec![(TENANT, share), (LANDLORD, Amount::from_micro_ccd(97_500_000))]);
    }

    #[test]
    fn objection_freezes_and_settlement_releases() {
        let mut s = proposed(ccd(700));
        object(&mut s, TENANT, h(7)).unwrap();
        assert_eq!(s.status, Status::Frozen);
        assert_eq!(s.dispute_evidence, vec![(TENANT, h(7))]);
        assert_eq!(approve(&mut s, LANDLORD), Err(Error::WrongStatus));
        // Different offers: nothing moves.
        assert!(settle(&mut s, LANDLORD, ccd(680)).unwrap().transfers.is_empty());
        assert!(settle(&mut s, TENANT, ccd(720)).unwrap().transfers.is_empty());
        assert_eq!(s.status, Status::Frozen);
        // Matching offers: released.
        let out = settle(&mut s, LANDLORD, ccd(720)).unwrap();
        assert_eq!(s.status, Status::Released);
        assert_eq!(out.transfers, vec![(TENANT, ccd(720)), (LANDLORD, ccd(30))]);
    }

    #[test]
    fn pause_blocks_agent_but_never_traps_funds() {
        let mut s = proposed(ccd(750));
        pause_agent(&mut s, AGENT).unwrap();
        assert!(s.agent_paused);
        approve(&mut s, LANDLORD).unwrap();
        let out = approve(&mut s, TENANT).unwrap();
        assert_eq!(s.status, Status::Released);
        assert_eq!(out.transfers, vec![(TENANT, ccd(750))]);
    }

    #[test]
    fn unpause_needs_both_humans_not_the_agent() {
        let mut s = funded();
        pause_agent(&mut s, AGENT).unwrap();
        assert_eq!(record_checkout(&mut s, AGENT, h(2)), Err(Error::AgentPaused));
        assert_eq!(vote_unpause(&mut s, AGENT), Err(Error::NotParty));
        vote_unpause(&mut s, LANDLORD).unwrap();
        assert_eq!(vote_unpause(&mut s, LANDLORD), Err(Error::AlreadyVoted));
        assert!(s.agent_paused);
        vote_unpause(&mut s, TENANT).unwrap();
        assert!(!s.agent_paused);
        assert!(record_checkout(&mut s, AGENT, h(2)).is_ok());
    }

    /// Byte encodings checked against the TypeScript codecs in the app and agent.
    #[test]
    fn encoding_vectors() {
        let s = State {
            landlord: AccountAddress([1u8; 32]), tenant: AccountAddress([2u8; 32]), agent: AccountAddress([3u8; 32]),
            deposit_amount: ccd(750), status: Status::Frozen, checkin_hash: h(4),
            checkout_hash: Some(h(5)), proposal_hash: None, model_version: Some("rules/v1".into()),
            tenant_share: Amount::from_micro_ccd(652_500_000), landlord_share: Amount::from_micro_ccd(97_500_000),
            landlord_approved: true, tenant_approved: false,
            dispute_evidence: vec![(AccountAddress([2u8; 32]), h(7))],
            agent_paused: true, landlord_unpause_vote: false, tenant_unpause_vote: true,
            landlord_settlement: Some(ccd(700)), tenant_settlement: None,
        };
        let hex = |b: Vec<u8>| b.iter().map(|x| format!("{:02x}", x)).collect::<String>();
        println!("STATE={}", hex(to_bytes(&s)));
        let p = ProposeParams { tenant_share: Amount::from_micro_ccd(652_500_000), proposal_hash: h(9), model_version: "rules/v1".into() };
        println!("PROPOSE={}", hex(to_bytes(&p)));
    }
}
