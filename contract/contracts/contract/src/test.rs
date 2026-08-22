#![cfg(test)]

use super::*;
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::token::{Client as TokenClient, StellarAssetClient};

const E10: i128 = 10_000_000; // 1 XLM in stroops

struct Setup {
    env: Env,
    id: Address,
    token: Address,
}

impl Setup {
    fn client(&self) -> ContractClient<'_> {
        ContractClient::new(&self.env, &self.id)
    }
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token = sac.address();

    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    client.init(&token);

    Setup { env, id: contract_id, token }
}

fn fund(s: &Setup, user: &Address, amount: i128) {
    StellarAssetClient::new(&s.env, &s.token).mint(user, &amount);
}

fn deposit(s: &Setup, user: &Address, amount: i128) {
    // invoke the contract entry point: it pulls XLM into escrow and credits the ledger
    s.client().deposit(user, &amount);
}

fn mint(s: &Setup, creator: &Address, uri: &str, royalty_bps: u32) -> u32 {
    s.client().mint(
        creator,
        &String::from_str(&s.env, uri),
        &royalty_bps,
    )
}

// ---------- init ----------

#[test]
#[should_panic(expected = "HostError: Error(Contract, #1)")]
fn test_double_init_panics() {
    let env = Env::default();
    env.mock_all_auths();
    let sac = env.register_stellar_asset_contract_v2(Address::generate(&env));
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    client.init(&sac.address());
    client.init(&sac.address());
}

// ---------- deposits ----------

#[test]
fn test_deposit_withdraw() {
    let s = setup();
    let alice = Address::generate(&s.env);

    fund(&s, &alice, 100 * E10);
    deposit(&s, &alice, 100 * E10);
    assert_eq!(s.client().balance_of(&alice), 100 * E10);
    // contract holds the escrowed XLM
    assert_eq!(TokenClient::new(&s.env, &s.token).balance(&s.client().address), 100 * E10);

    s.client().withdraw(&alice, &(30 * E10));
    assert_eq!(s.client().balance_of(&alice), 70 * E10);
}

#[test]
#[should_panic(expected = "HostError: Error(Contract, #15)")]
fn test_overwithdraw_panics() {
    let s = setup();
    let alice = Address::generate(&s.env);
    fund(&s, &alice, 50 * E10);
    deposit(&s, &alice, 50 * E10);
    s.client().withdraw(&alice, &(60 * E10));
}

// ---------- minting ----------

#[test]
fn test_mint_metadata() {
    let s = setup();
    let alice = Address::generate(&s.env);

    let id1 = mint(&s, &alice, "ipfs://pixel-1", 500);
    let id2 = mint(&s, &alice, "ipfs://pixel-2", 0);
    assert_eq!(id1, 1);
    assert_eq!(id2, 2);
    assert_eq!(s.client().total_supply(), 2);

    let t = s.client().get_token(&id1);
    assert_eq!(t.owner, alice);
    assert_eq!(t.creator, alice);
    assert_eq!(t.uri, String::from_str(&s.env, "ipfs://pixel-1"));
    assert_eq!(t.royalty_bps, 500);

    let owned = s.client().tokens_by_owner(&alice);
    assert_eq!(owned.len(), 2);
    assert_eq!(owned.get(0).unwrap(), 1);
}

#[test]
#[should_panic(expected = "HostError: Error(Contract, #3)")]
fn test_mint_royalty_too_high() {
    let s = setup();
    let alice = Address::generate(&s.env);
    mint(&s, &alice, "ipfs://greedy", 1001); // max is 10% = 1000 bps
}

// ---------- fixed-price listings ----------

#[test]
fn test_list_and_buy_splits_royalty() {
    let s = setup();
    let creator = Address::generate(&s.env); // earns royalty
    let seller = Address::generate(&s.env); // current owner
    let buyer = Address::generate(&s.env);

    // creator mints, then gifts the NFT to the seller
    let id = mint(&s, &creator, "ipfs://art-1", 1000); // 10%
    assert_eq!(s.client().get_token(&id).owner, creator);
    s.client().transfer(&creator, &seller, &id);
    assert_eq!(s.client().get_token(&id).owner, seller);

    s.client().list(&seller, &id, &(1000 * E10));

    fund(&s, &buyer, 1000 * E10);
    deposit(&s, &buyer, 1000 * E10);

    s.client().buy(&buyer, &id);

    assert_eq!(s.client().get_token(&id).owner, buyer);
    // creator gets 10% of 1000 = 100 XLM (royalty enforced)
    assert_eq!(s.client().balance_of(&creator), 100 * E10);
    // seller gets the remaining 90% = 900 XLM (as internal balance)
    assert_eq!(s.client().balance_of(&seller), 900 * E10);
    assert!(s.client().get_listing(&id).is_none());

    // listing gone -> buying again fails
    assert_eq!(
        s.client().try_buy(&buyer, &id),
        Err(Ok(Error::NotListed))
    );
}

#[test]
#[should_panic(expected = "HostError: Error(Contract, #15)")]
fn test_buy_insufficient_escrow_balance() {
    let s = setup();
    let seller = Address::generate(&s.env);
    let buyer = Address::generate(&s.env);

    let id = mint(&s, &seller, "ipfs://art-2", 0);
    s.client().list(&seller, &id, &(500 * E10));

    // buyer has no internal balance at all
    s.client().buy(&buyer, &id);
}

#[test]
fn test_cancel_listing_returns_nft() {
    let s = setup();
    let seller = Address::generate(&s.env);
    let id = mint(&s, &seller, "ipfs://art-3", 100);

    s.client().list(&seller, &id, &(42 * E10));
    s.client().cancel_listing(&seller, &id);

    assert_eq!(s.client().get_token(&id).owner, seller);
    assert!(s.client().get_listing(&id).is_none());
}

#[test]
#[should_panic(expected = "HostError: Error(Contract, #6)")]
fn test_list_by_non_owner_panics() {
    let s = setup();
    let owner = Address::generate(&s.env);
    let stranger = Address::generate(&s.env);
    let id = mint(&s, &owner, "ipfs://art-4", 0);
    s.client().list(&stranger, &id, &(1 * E10));
}

// ---------- auctions ----------

#[test]
fn test_auction_bid_settle() {
    let s = setup();
    let creator = Address::generate(&s.env);
    let bidder1 = Address::generate(&s.env);
    let bidder2 = Address::generate(&s.env);

    let id = mint(&s, &creator, "ipfs://auction-1", 1000); // 10% royalty

    s.client().create_auction(&creator, &id, &(100 * E10), &3600);
    assert_eq!(s.client().get_token(&id).owner, s.client().address); // escrowed by contract

    fund(&s, &bidder1, 200 * E10);
    fund(&s, &bidder2, 300 * E10);
    deposit(&s, &bidder1, 200 * E10);
    deposit(&s, &bidder2, 300 * E10);

    s.client().bid(&bidder1, &id, &(150 * E10));
    assert_eq!(s.client().balance_of(&bidder1), 50 * E10);

    // outbid: bidder1 refunded, bidder2 funds escrowed
    s.client().bid(&bidder2, &id, &(180 * E10));
    assert_eq!(s.client().balance_of(&bidder1), 200 * E10);
    assert_eq!(s.client().balance_of(&bidder2), 120 * E10);

    // lower bid rejected
    assert_eq!(
        s.client().try_bid(&bidder1, &id, &(170 * E10)),
        Err(Ok(Error::BidTooLow))
    );

    // cannot settle before deadline
    assert_eq!(
        s.client().try_settle_auction(&id),
        Err(Ok(Error::AuctionNotEnded))
    );

    // time travel past auction end
    s.env.ledger().with_mut(|li| li.timestamp += 3601);

    // late bids rejected
    assert_eq!(
        s.client().try_bid(&bidder1, &id, &(999 * E10)),
        Err(Ok(Error::AuctionEnded))
    );

    s.client().settle_auction(&id);

    assert_eq!(s.client().get_token(&id).owner, bidder2); // winner
    // winner's escrowed 180 XLM distributed: 18 to creator, 162 to seller(=creator here)
    assert_eq!(s.client().balance_of(&creator), 180 * E10);
    assert!(s.client().get_auction(&id).is_none());
}

#[test]
fn test_auction_first_bid_must_meet_start_price() {
    let s = setup();
    let seller = Address::generate(&s.env);
    let bidder = Address::generate(&s.env);
    let id = mint(&s, &seller, "ipfs://auction-2", 0);

    s.client().create_auction(&seller, &id, &(100 * E10), &3600);
    fund(&s, &bidder, 1000 * E10);
    deposit(&s, &bidder, 1000 * E10);

    assert_eq!(
        s.client().try_bid(&bidder, &id, &(99 * E10)),
        Err(Ok(Error::BidTooLow))
    );
    s.client().bid(&bidder, &id, &(100 * E10)); // exactly start price is ok
    assert_eq!(s.client().get_auction(&id).unwrap().top_bid, 100 * E10);
}

#[test]
fn test_cancel_auction_without_bids() {
    let s = setup();
    let seller = Address::generate(&s.env);
    let id = mint(&s, &seller, "ipfs://auction-3", 0);

    s.client().create_auction(&seller, &id, &(50 * E10), &3600);
    s.client().cancel_auction(&seller, &id);
    assert_eq!(s.client().get_token(&id).owner, seller);
    assert!(s.client().get_auction(&id).is_none());
}

#[test]
#[should_panic(expected = "HostError: Error(Contract, #14)")]
fn test_cancel_auction_with_bids_panics() {
    let s = setup();
    let seller = Address::generate(&s.env);
    let bidder = Address::generate(&s.env);
    let id = mint(&s, &seller, "ipfs://auction-4", 0);

    s.client().create_auction(&seller, &id, &(50 * E10), &3600);
    fund(&s, &bidder, 60 * E10);
    deposit(&s, &bidder, 60 * E10);
    s.client().bid(&bidder, &id, &(60 * E10));
    s.client().cancel_auction(&seller, &id);
}

// ---------- offers ----------

#[test]
fn test_offer_accept_flow() {
    let s = setup();
    let creator = Address::generate(&s.env);
    let buyer = Address::generate(&s.env);

    let id = mint(&s, &creator, "ipfs://offer-1", 1000); // 10%

    fund(&s, &buyer, 300 * E10);
    deposit(&s, &buyer, 300 * E10);

    s.client().make_offer(&buyer, &id, &(300 * E10));
    assert_eq!(s.client().balance_of(&buyer), 0); // escrowed
    assert_eq!(s.client().offer_amount(&id, &buyer), 300 * E10);

    let offers = s.client().get_offers(&id);
    assert_eq!(offers.len(), 1);
    assert_eq!(offers.get(0).unwrap().buyer, buyer);

    s.client().accept_offer(&creator, &id, &buyer);

    assert_eq!(s.client().get_token(&id).owner, buyer);
    // escrowed offer split: 30 royalty to creator, 270 to seller(=creator)
    assert_eq!(s.client().balance_of(&creator), 300 * E10);
    assert_eq!(s.client().offer_amount(&id, &buyer), 0);
}

#[test]
fn test_offer_cancel_refunds() {
    let s = setup();
    let owner = Address::generate(&s.env);
    let offerer = Address::generate(&s.env);
    let id = mint(&s, &owner, "ipfs://offer-2", 0);

    fund(&s, &offerer, 100 * E10);
    deposit(&s, &offerer, 100 * E10);

    s.client().make_offer(&offerer, &id, &(100 * E10));
    s.client().cancel_offer(&offerer, &id);

    assert_eq!(s.client().balance_of(&offerer), 100 * E10);
    assert_eq!(s.client().offer_amount(&id, &offerer), 0);
}

#[test]
fn test_make_offer_replaces_previous_with_refund() {
    let s = setup();
    let owner = Address::generate(&s.env);
    let offerer = Address::generate(&s.env);
    let id = mint(&s, &owner, "ipfs://offer-3", 0);

    fund(&s, &offerer, 200 * E10);
    deposit(&s, &offerer, 200 * E10);

    s.client().make_offer(&offerer, &id, &(80 * E10));
    // raising your own offer refunds the old escrow first
    s.client().make_offer(&offerer, &id, &(120 * E10));
    assert_eq!(s.client().balance_of(&offerer), 80 * E10);
    assert_eq!(s.client().offer_amount(&id, &offerer), 120 * E10);
}

#[test]
#[should_panic(expected = "HostError: Error(Contract, #16)")]
fn test_accept_missing_offer_panics() {
    let s = setup();
    let owner = Address::generate(&s.env);
    let stranger = Address::generate(&s.env);
    let id = mint(&s, &owner, "ipfs://offer-4", 0);
    s.client().accept_offer(&owner, &id, &stranger);
}

#[test]
#[should_panic(expected = "HostError: Error(Contract, #15)")]
fn test_offer_insufficient_balance_panics() {
    let s = setup();
    let owner = Address::generate(&s.env);
    let broke = Address::generate(&s.env);
    let id = mint(&s, &owner, "ipfs://offer-5", 0);
    s.client().make_offer(&broke, &id, &(10 * E10));
}

