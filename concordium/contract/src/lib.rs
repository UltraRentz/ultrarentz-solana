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
#![cfg_attr(not(feature = "std"), no_std)]
#![allow(deprecated)]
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
#[derive(Serialize, SchemaType, Clone, Debug)]
pub struct State {
    pub landlord: AccountAddress,
    pub tenant: AccountAddress,
    /// The Deposit Agent's own account (opened by the landlord's identity).
    pub agent: AccountAddress,
    pub deposit_amount: Amount,
    pub status: Status,
    /// SHA-256 of the check-in inventory report.
    pub checkin_hash: HashSha2256,
    /// SHA-256 of the check-out inventory report (bought by the agent).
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

fn sender_account(ctx: &impl HasReceiveContext) -> ContractResult<AccountAddress> {
    match ctx.sender() {
        Address::Account(a) => Ok(a),
        Address::Contract(_) => Err(Error::NotAnAccount),
    }
}

/// Is the caller the landlord or the tenant? Returns true for landlord.
fn which_party(state: &State, who: AccountAddress) -> ContractResult<bool> {
    if who == state.landlord {
        Ok(true)
    } else if who == state.tenant {
        Ok(false)
    } else {
        Err(Error::NotParty)
    }
}

/// The landlord creates the contract for one tenancy.
#[init(contract = "ultrarentz_deposit", parameter = "InitParams", event = "Event", enable_logger)]
fn init(ctx: &impl HasInitContext, _state_builder: &mut StateBuilder<impl HasStateApi>, logger: &mut impl HasLogger) -> InitResult<State> {
    let params: InitParams = ctx.parameter_cursor().get()?;
    let landlord = ctx.init_origin();
    logger.log(&Event::Created {
        landlord,
        tenant: params.tenant,
        agent: params.agent,
        deposit_amount: params.deposit_amount,
    })?;
    Ok(State {
        landlord,
        tenant: params.tenant,
        agent: params.agent,
        deposit_amount: params.deposit_amount,
        status: Status::AwaitingDeposit,
        checkin_hash: params.checkin_hash,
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
    })
}

/// The tenant pays the deposit, in full.
#[receive(contract = "ultrarentz_deposit", name = "deposit", payable, mutable, enable_logger, error = "Error")]
fn deposit(ctx: &impl HasReceiveContext, host: &mut impl HasHost<State>, amount: Amount, logger: &mut impl HasLogger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let state = host.state_mut();
    ensure!(who == state.tenant, Error::NotTenant);
    ensure!(state.status == Status::AwaitingDeposit, Error::WrongStatus);
    ensure!(amount == state.deposit_amount, Error::WrongAmount);
    state.status = Status::Held;
    logger.log(&Event::Deposited { amount })?;
    Ok(())
}

/// The agent records the hash of the check-out report it paid for.
#[receive(contract = "ultrarentz_deposit", name = "recordCheckout", parameter = "HashSha2256", mutable, enable_logger, error = "Error")]
fn record_checkout(ctx: &impl HasReceiveContext, host: &mut impl HasHost<State>, logger: &mut impl HasLogger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let checkout_hash: HashSha2256 = ctx.parameter_cursor().get()?;
    let state = host.state_mut();
    ensure!(who == state.agent, Error::NotAgent);
    ensure!(!state.agent_paused, Error::AgentPaused);
    ensure!(state.status == Status::Held, Error::WrongStatus);
    state.checkout_hash = Some(checkout_hash);
    logger.log(&Event::CheckoutRecorded { checkout_hash })?;
    Ok(())
}

/// The agent proposes a split. It cannot move any money.
#[receive(contract = "ultrarentz_deposit", name = "propose", parameter = "ProposeParams", mutable, enable_logger, error = "Error")]
fn propose(ctx: &impl HasReceiveContext, host: &mut impl HasHost<State>, logger: &mut impl HasLogger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let params: ProposeParams = ctx.parameter_cursor().get()?;
    let state = host.state_mut();
    ensure!(who == state.agent, Error::NotAgent);
    ensure!(!state.agent_paused, Error::AgentPaused);
    ensure!(state.status == Status::Held, Error::WrongStatus);
    ensure!(state.checkout_hash.is_some(), Error::NoCheckoutReport);
    ensure!(params.tenant_share <= state.deposit_amount, Error::ShareExceedsDeposit);
    let landlord_share = state.deposit_amount - params.tenant_share;
    state.tenant_share = params.tenant_share;
    state.landlord_share = landlord_share;
    state.proposal_hash = Some(params.proposal_hash);
    state.model_version = Some(params.model_version);
    state.landlord_approved = false;
    state.tenant_approved = false;
    state.status = Status::Proposed;
    logger.log(&Event::Proposed {
        tenant_share: params.tenant_share,
        landlord_share,
        proposal_hash: params.proposal_hash,
    })?;
    Ok(())
}

/// Pay out both shares and mark the deposit released.
fn pay_out(host: &mut impl HasHost<State>, tenant_amount: Amount, logger: &mut impl HasLogger) -> ContractResult<()> {
    let (tenant, landlord, total) = {
        let s = host.state();
        (s.tenant, s.landlord, s.deposit_amount)
    };
    let landlord_amount = total - tenant_amount;
    host.state_mut().status = Status::Released;
    if tenant_amount > Amount::zero() {
        host.invoke_transfer(&tenant, tenant_amount)?;
    }
    if landlord_amount > Amount::zero() {
        host.invoke_transfer(&landlord, landlord_amount)?;
    }
    logger.log(&Event::Released { tenant_amount, landlord_amount })?;
    Ok(())
}

/// Landlord or tenant approves the proposal. When both have, funds release.
/// Works even if the agent is paused.
#[receive(contract = "ultrarentz_deposit", name = "approve", mutable, enable_logger, error = "Error")]
fn approve(ctx: &impl HasReceiveContext, host: &mut impl HasHost<State>, logger: &mut impl HasLogger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let (both, tenant_share) = {
        let state = host.state_mut();
        let is_landlord = which_party(state, who)?;
        ensure!(state.status == Status::Proposed, Error::WrongStatus);
        if is_landlord {
            state.landlord_approved = true;
        } else {
            state.tenant_approved = true;
        }
        (state.landlord_approved && state.tenant_approved, state.tenant_share)
    };
    logger.log(&Event::Approved { by: who })?;
    if both {
        pay_out(host, tenant_share, logger)?;
    }
    Ok(())
}

/// Landlord or tenant objects. Funds freeze and the evidence hash is logged.
#[receive(contract = "ultrarentz_deposit", name = "object", parameter = "HashSha2256", mutable, enable_logger, error = "Error")]
fn object(ctx: &impl HasReceiveContext, host: &mut impl HasHost<State>, logger: &mut impl HasLogger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let evidence_hash: HashSha2256 = ctx.parameter_cursor().get()?;
    let state = host.state_mut();
    which_party(state, who)?;
    ensure!(
        state.status == Status::Held || state.status == Status::Proposed,
        Error::WrongStatus
    );
    state.status = Status::Frozen;
    state.dispute_evidence.push((who, evidence_hash));
    logger.log(&Event::Objected { by: who, evidence_hash })?;
    Ok(())
}

/// Release a frozen deposit when landlord and tenant both offer the same
/// tenant share (for example after a deposit scheme's adjudication).
#[receive(contract = "ultrarentz_deposit", name = "settle", parameter = "Amount", mutable, enable_logger, error = "Error")]
fn settle(ctx: &impl HasReceiveContext, host: &mut impl HasHost<State>, logger: &mut impl HasLogger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let tenant_share: Amount = ctx.parameter_cursor().get()?;
    let agreed = {
        let state = host.state_mut();
        let is_landlord = which_party(state, who)?;
        ensure!(state.status == Status::Frozen, Error::WrongStatus);
        ensure!(tenant_share <= state.deposit_amount, Error::ShareExceedsDeposit);
        if is_landlord {
            state.landlord_settlement = Some(tenant_share);
        } else {
            state.tenant_settlement = Some(tenant_share);
        }
        state.landlord_settlement.is_some() && state.landlord_settlement == state.tenant_settlement
    };
    logger.log(&Event::SettlementOffered { by: who, tenant_share })?;
    if agreed {
        pay_out(host, tenant_share, logger)?;
    }
    Ok(())
}

/// Pause the agent. The agent can pause itself (e.g. when its monitor sees
/// money moving outside the expected flow); landlord or tenant can too.
#[receive(contract = "ultrarentz_deposit", name = "pauseAgent", mutable, enable_logger, error = "Error")]
fn pause_agent(ctx: &impl HasReceiveContext, host: &mut impl HasHost<State>, logger: &mut impl HasLogger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let state = host.state_mut();
    ensure!(who == state.agent || who == state.landlord || who == state.tenant, Error::NotParty);
    state.agent_paused = true;
    state.landlord_unpause_vote = false;
    state.tenant_unpause_vote = false;
    logger.log(&Event::AgentPaused { by: who })?;
    Ok(())
}

/// Landlord and tenant each vote to switch the agent back on. Needs both.
#[receive(contract = "ultrarentz_deposit", name = "voteUnpause", mutable, enable_logger, error = "Error")]
fn vote_unpause(ctx: &impl HasReceiveContext, host: &mut impl HasHost<State>, logger: &mut impl HasLogger) -> ContractResult<()> {
    let who = sender_account(ctx)?;
    let state = host.state_mut();
    let is_landlord = which_party(state, who)?;
    ensure!(state.agent_paused, Error::NotPaused);
    if is_landlord {
        ensure!(!state.landlord_unpause_vote, Error::AlreadyVoted);
        state.landlord_unpause_vote = true;
    } else {
        ensure!(!state.tenant_unpause_vote, Error::AlreadyVoted);
        state.tenant_unpause_vote = true;
    }
    logger.log(&Event::UnpauseVote { by: who })?;
    if state.landlord_unpause_vote && state.tenant_unpause_vote {
        state.agent_paused = false;
        state.landlord_unpause_vote = false;
        state.tenant_unpause_vote = false;
        logger.log(&Event::AgentUnpaused)?;
    }
    Ok(())
}

/// Read the full state (for the timeline page).
#[receive(contract = "ultrarentz_deposit", name = "view", return_value = "State", error = "Error")]
fn view(_ctx: &impl HasReceiveContext, host: &impl HasHost<State>) -> ContractResult<State> {
    Ok(host.state().clone())
}

#[concordium_cfg_test]
mod tests {
    use super::*;
    use test_infrastructure::*;

    const LANDLORD: AccountAddress = AccountAddress([1u8; 32]);
    const TENANT: AccountAddress = AccountAddress([2u8; 32]);
    const AGENT: AccountAddress = AccountAddress([3u8; 32]);
    const STRANGER: AccountAddress = AccountAddress([9u8; 32]);
    const DEPOSIT: Amount = Amount::from_micro_ccd(1_000_000_000);

    fn h(b: u8) -> HashSha2256 { HashSha2256([b; 32]) }

    fn setup() -> TestHost<State> {
        let params = to_bytes(&InitParams { tenant: TENANT, agent: AGENT, deposit_amount: DEPOSIT, checkin_hash: h(1) });
        let mut ctx = TestInitContext::empty();
        ctx.set_init_origin(LANDLORD);
        ctx.set_parameter(&params);
        let mut sb = TestStateBuilder::new();
        let mut logger = TestLogger::init();
        let state = init(&ctx, &mut sb, &mut logger).expect("init");
        TestHost::new(state, sb)
    }

    fn ctx_from<'a>(who: AccountAddress, param: &'a [u8]) -> TestReceiveContext<'a> {
        let mut ctx = TestReceiveContext::empty();
        ctx.set_sender(Address::Account(who));
        ctx.set_parameter(param);
        ctx
    }

    fn funded() -> TestHost<State> {
        let mut host = setup();
        host.set_self_balance(DEPOSIT);
        let mut lg = TestLogger::init();
        deposit(&ctx_from(TENANT, &[]), &mut host, DEPOSIT, &mut lg).unwrap();
        host
    }

    fn proposed(tenant_share: Amount) -> TestHost<State> {
        let mut host = funded();
        let mut lg = TestLogger::init();
        let p = to_bytes(&h(2));
        record_checkout(&ctx_from(AGENT, &p), &mut host, &mut lg).unwrap();
        let pp = to_bytes(&ProposeParams { tenant_share, proposal_hash: h(3), model_version: "claude/prompt-v1".into() });
        propose(&ctx_from(AGENT, &pp), &mut host, &mut lg).unwrap();
        host
    }

    #[concordium_test]
    fn deposit_must_be_full_and_from_tenant() {
        let mut host = setup();
        let mut lg = TestLogger::init();
        claim_eq!(deposit(&ctx_from(STRANGER, &[]), &mut host, DEPOSIT, &mut lg), Err(Error::NotTenant));
        claim_eq!(deposit(&ctx_from(TENANT, &[]), &mut host, Amount::from_ccd(1), &mut lg), Err(Error::WrongAmount));
        claim_eq!(deposit(&ctx_from(TENANT, &[]), &mut host, DEPOSIT, &mut lg), Ok(()));
        claim_eq!(host.state().status, Status::Held);
    }

    #[concordium_test]
    fn agent_cannot_propose_more_than_deposit_or_without_report() {
        let mut host = funded();
        let mut lg = TestLogger::init();
        let pp = to_bytes(&ProposeParams { tenant_share: DEPOSIT, proposal_hash: h(3), model_version: "v1".into() });
        claim_eq!(propose(&ctx_from(AGENT, &pp), &mut host, &mut lg), Err(Error::NoCheckoutReport));
        let p = to_bytes(&h(2));
        record_checkout(&ctx_from(AGENT, &p), &mut host, &mut lg).unwrap();
        let too_much = to_bytes(&ProposeParams { tenant_share: Amount::from_ccd(2000), proposal_hash: h(3), model_version: "v1".into() });
        claim_eq!(propose(&ctx_from(AGENT, &too_much), &mut host, &mut lg), Err(Error::ShareExceedsDeposit));
        claim_eq!(propose(&ctx_from(LANDLORD, &pp), &mut host, &mut lg), Err(Error::NotAgent));
    }

    #[concordium_test]
    fn release_needs_both_approvals() {
        let tenant_share = Amount::from_ccd(800);
        let mut host = proposed(tenant_share);
        let mut lg = TestLogger::init();
        approve(&ctx_from(LANDLORD, &[]), &mut host, &mut lg).unwrap();
        claim_eq!(host.state().status, Status::Proposed);
        claim!(host.get_transfers().is_empty());
        claim_eq!(approve(&ctx_from(AGENT, &[]), &mut host, &mut lg), Err(Error::NotParty));
        approve(&ctx_from(TENANT, &[]), &mut host, &mut lg).unwrap();
        claim_eq!(host.state().status, Status::Released);
        claim_eq!(host.get_transfers(), [(TENANT, tenant_share), (LANDLORD, Amount::from_ccd(200))]);
    }

    #[concordium_test]
    fn objection_freezes_and_settlement_releases() {
        let mut host = proposed(Amount::from_ccd(800));
        let mut lg = TestLogger::init();
        let ev = to_bytes(&h(7));
        object(&ctx_from(TENANT, &ev), &mut host, &mut lg).unwrap();
        claim_eq!(host.state().status, Status::Frozen);
        claim_eq!(host.state().dispute_evidence, vec![(TENANT, h(7))]);
        claim_eq!(approve(&ctx_from(LANDLORD, &[]), &mut host, &mut lg), Err(Error::WrongStatus));
        // Different offers: nothing moves.
        let l = to_bytes(&Amount::from_ccd(850));
        let t = to_bytes(&Amount::from_ccd(900));
        settle(&ctx_from(LANDLORD, &l), &mut host, &mut lg).unwrap();
        settle(&ctx_from(TENANT, &t), &mut host, &mut lg).unwrap();
        claim_eq!(host.state().status, Status::Frozen);
        // Matching offers: released.
        settle(&ctx_from(LANDLORD, &t), &mut host, &mut lg).unwrap();
        claim_eq!(host.state().status, Status::Released);
        claim_eq!(host.get_transfers(), [(TENANT, Amount::from_ccd(900)), (LANDLORD, Amount::from_ccd(100))]);
    }

    #[concordium_test]
    fn pause_blocks_agent_but_never_traps_funds() {
        let mut host = proposed(Amount::from_ccd(1000));
        let mut lg = TestLogger::init();
        pause_agent(&ctx_from(AGENT, &[]), &mut host, &mut lg).unwrap();
        claim!(host.state().agent_paused);
        // Humans can still release while the agent is paused.
        approve(&ctx_from(LANDLORD, &[]), &mut host, &mut lg).unwrap();
        approve(&ctx_from(TENANT, &[]), &mut host, &mut lg).unwrap();
        claim_eq!(host.state().status, Status::Released);
    }

    #[concordium_test]
    fn unpause_needs_both_humans_not_the_agent() {
        let mut host = funded();
        let mut lg = TestLogger::init();
        pause_agent(&ctx_from(AGENT, &[]), &mut host, &mut lg).unwrap();
        let p = to_bytes(&h(2));
        claim_eq!(record_checkout(&ctx_from(AGENT, &p), &mut host, &mut lg), Err(Error::AgentPaused));
        claim_eq!(vote_unpause(&ctx_from(AGENT, &[]), &mut host, &mut lg), Err(Error::NotParty));
        vote_unpause(&ctx_from(LANDLORD, &[]), &mut host, &mut lg).unwrap();
        claim!(host.state().agent_paused);
        vote_unpause(&ctx_from(TENANT, &[]), &mut host, &mut lg).unwrap();
        claim!(!host.state().agent_paused);
        claim_eq!(record_checkout(&ctx_from(AGENT, &p), &mut host, &mut lg), Ok(()));
    }
}

#[cfg(test)]
mod vectors {
    // Prints byte encodings so the TypeScript codecs (app + agent) can be checked against Rust.
    #![allow(deprecated)]
    use super::*;
    #[test]
    fn print_vectors() {
        let s = State {
            landlord: AccountAddress([1u8; 32]), tenant: AccountAddress([2u8; 32]), agent: AccountAddress([3u8; 32]),
            deposit_amount: Amount::from_ccd(750), status: Status::Frozen, checkin_hash: HashSha2256([4u8; 32]),
            checkout_hash: Some(HashSha2256([5u8; 32])), proposal_hash: None, model_version: Some("rules/v1".into()),
            tenant_share: Amount::from_micro_ccd(652_500_000), landlord_share: Amount::from_micro_ccd(97_500_000),
            landlord_approved: true, tenant_approved: false,
            dispute_evidence: vec![(AccountAddress([2u8; 32]), HashSha2256([7u8; 32]))],
            agent_paused: true, landlord_unpause_vote: false, tenant_unpause_vote: true,
            landlord_settlement: Some(Amount::from_ccd(700)), tenant_settlement: None,
        };
        println!("STATE={}", to_bytes(&s).iter().map(|b| format!("{:02x}", b)).collect::<String>());
        let p = ProposeParams { tenant_share: Amount::from_micro_ccd(652_500_000), proposal_hash: HashSha2256([9u8; 32]), model_version: "rules/v1".into() };
        println!("PROPOSE={}", to_bytes(&p).iter().map(|b| format!("{:02x}", b)).collect::<String>());
    }
}
