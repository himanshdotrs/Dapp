#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, symbol_short, token,
    Address, Env, Map, String, Vec,
};

// ---------------- Types ----------------

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Token {
    pub owner: Address,
    pub creator: Address,
    pub uri: String,
    pub royalty_bps: u32, // basis points of sale price, max 1000 = 10%
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Listing {
    pub seller: Address,
    pub price: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Auction {
    pub seller: Address,
    pub start_price: i128,
    pub end_time: u64,
    pub top_bidder: Option<Address>,
    pub top_bid: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OfferInfo {
    pub buyer: Address,
    pub amount: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Token,    // payment token address (native XLM SAC)
    Balances, // Map<Address, i128> internal escrow ledger
    Tokens,   // Map<u32, Token>
    Listings, // Map<u32, Listing>
    Auctions, // Map<u32, Auction>
    Offers,   // Map<u32, Map<Address, i128>> escrowed offers
    Supply,   // u32 total minted
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    RoyaltyTooHigh = 3,
    InvalidAmount = 4,
    TokenNotFound = 5,
    NotTokenOwner = 6,
    AlreadyListed = 7,
    NotListed = 8,
    AuctionActive = 9,
    NoActiveAuction = 10,
    AuctionNotEnded = 11,
    AuctionEnded = 12,
    BidTooLow = 13,
    HasBids = 14,
    InsufficientBalance = 15,
    OfferNotFound = 16,
}

const MAX_ROYALTY_BPS: u32 = 1000; // 10%
const BPS_DEN: i128 = 10_000;
const TTL_THRESHOLD: u32 = 100;
const TTL_EXTEND: u32 = 400_000;

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    // ---------- setup ----------

    pub fn init(env: Env, token: Address) -> Result<(), Error> {
        let storage = env.storage().instance();
        if storage.has(&DataKey::Token) {
            return Err(Error::AlreadyInitialized);
        }
        storage.set(&DataKey::Token, &token);
        storage.set(&DataKey::Balances, &Map::<Address, i128>::new(&env));
        storage.set(&DataKey::Tokens, &Map::<u32, Token>::new(&env));
        storage.set(&DataKey::Listings, &Map::<u32, Listing>::new(&env));
        storage.set(&DataKey::Auctions, &Map::<u32, Auction>::new(&env));
        storage.set(&DataKey::Offers, &Map::<u32, Map<Address, i128>>::new(&env));
        storage.set(&DataKey::Supply, &0u32);
        Self::bump(&env);
        Ok(())
    }

    // ---------- escrow ledger ----------

    pub fn deposit(env: Env, from: Address, amount: i128) -> Result<(), Error> {
        from.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let token = Self::token_addr(&env);
        token::Client::new(&env, &token).transfer(&from, &env.current_contract_address(), &amount);
        Self::add_balance(&env, &from, amount);
        env.events().publish((symbol_short!("deposit"),), (from, amount));
        Self::bump(&env);
        Ok(())
    }

    pub fn withdraw(env: Env, to: Address, amount: i128) -> Result<(), Error> {
        to.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if Self::balance_of(env.clone(), to.clone()) < amount {
            return Err(Error::InsufficientBalance);
        }
        Self::add_balance(&env, &to, -amount);
        let token = Self::token_addr(&env);
        token::Client::new(&env, &token).transfer(&env.current_contract_address(), &to, &amount);
        env.events().publish((symbol_short!("withdraw"),), (to, amount));
        Self::bump(&env);
        Ok(())
    }

    pub fn balance_of(env: Env, user: Address) -> i128 {
        let balances: Map<Address, i128> = env.storage().instance().get(&DataKey::Balances).unwrap();
        balances.get(user).unwrap_or(0)
    }

    // ---------- minting ----------

    pub fn mint(env: Env, creator: Address, uri: String, royalty_bps: u32) -> Result<u32, Error> {
        creator.require_auth();
        if royalty_bps > MAX_ROYALTY_BPS {
            return Err(Error::RoyaltyTooHigh);
        }
        let mut supply: u32 = env.storage().instance().get(&DataKey::Supply).unwrap_or(0);
        supply += 1;
        let id = supply;
        let t = Token { owner: creator.clone(), creator: creator.clone(), uri: uri.clone(), royalty_bps };
        let mut tokens: Map<u32, Token> = env.storage().instance().get(&DataKey::Tokens).unwrap();
        tokens.set(id, t);
        env.storage().instance().set(&DataKey::Tokens, &tokens);
        env.storage().instance().set(&DataKey::Supply, &supply);
        env.events().publish((symbol_short!("mint"),), (id, creator, uri, royalty_bps));
        Self::bump(&env);
        Ok(id)
    }

    pub fn get_token(env: Env, id: u32) -> Token {
        let tokens: Map<u32, Token> = env.storage().instance().get(&DataKey::Tokens).unwrap();
        tokens.get(id).unwrap_or_else(|| panic_with_error!(&env, Error::TokenNotFound))
    }

    pub fn total_supply(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::Supply).unwrap_or(0)
    }

    pub fn transfer(env: Env, from: Address, to: Address, id: u32) -> Result<(), Error> {
        from.require_auth();
        let t = Self::get_token(env.clone(), id);
        if t.owner != from {
            return Err(Error::NotTokenOwner); // also blocks listed/auctioned NFTs
        }
        Self::set_owner(&env, id, to.clone());
        env.events().publish((symbol_short!("xfer"),), (id, from, to));
        Self::bump(&env);
        Ok(())
    }

    pub fn tokens_by_owner(env: Env, owner: Address) -> Vec<u32> {
        let tokens: Map<u32, Token> = env.storage().instance().get(&DataKey::Tokens).unwrap();
        let mut out = Vec::new(&env);
        for (id, t) in tokens.iter() {
            if t.owner == owner {
                out.push_back(id);
            }
        }
        out
    }

    // ---------- fixed-price listings ----------

    pub fn list(env: Env, seller: Address, id: u32, price: i128) -> Result<(), Error> {
        seller.require_auth();
        if price <= 0 {
            return Err(Error::InvalidAmount);
        }
        let mut tokens: Map<u32, Token> = env.storage().instance().get(&DataKey::Tokens).unwrap();
        let mut t = tokens.get(id).ok_or(Error::TokenNotFound)?;
        if t.owner != seller {
            return Err(Error::NotTokenOwner);
        }
        let auctions: Map<u32, Auction> = env.storage().instance().get(&DataKey::Auctions).unwrap();
        if auctions.contains_key(id) {
            return Err(Error::AuctionActive);
        }
        let mut listings: Map<u32, Listing> = env.storage().instance().get(&DataKey::Listings).unwrap();
        if listings.contains_key(id) {
            return Err(Error::AlreadyListed);
        }
        listings.set(id, Listing { seller: seller.clone(), price });
        t.owner = env.current_contract_address(); // escrow NFT with contract
        tokens.set(id, t);
        env.storage().instance().set(&DataKey::Listings, &listings);
        env.storage().instance().set(&DataKey::Tokens, &tokens);
        env.events().publish((symbol_short!("list"),), (id, seller, price));
        Self::bump(&env);
        Ok(())
    }

    pub fn cancel_listing(env: Env, seller: Address, id: u32) -> Result<(), Error> {
        seller.require_auth();
        let mut listings: Map<u32, Listing> = env.storage().instance().get(&DataKey::Listings).unwrap();
        let l = listings.get(id).ok_or(Error::NotListed)?;
        if l.seller != seller {
            return Err(Error::NotTokenOwner);
        }
        listings.remove(id);
        Self::set_owner(&env, id, seller.clone());
        env.storage().instance().set(&DataKey::Listings, &listings);
        env.events().publish((symbol_short!("unlist"),), (id, seller));
        Self::bump(&env);
        Ok(())
    }

    pub fn buy(env: Env, buyer: Address, id: u32) -> Result<(), Error> {
        buyer.require_auth();
        let mut listings: Map<u32, Listing> = env.storage().instance().get(&DataKey::Listings).unwrap();
        let l = listings.get(id).ok_or(Error::NotListed)?;
        if Self::balance_of(env.clone(), buyer.clone()) < l.price {
            return Err(Error::InsufficientBalance);
        }
        let t = Self::get_token(env.clone(), id);
        Self::settle_payment(&env, &t, &l.seller, l.price, Some(buyer.clone()));
        listings.remove(id);
        env.storage().instance().set(&DataKey::Listings, &listings);
        Self::set_owner(&env, id, buyer.clone());
        env.events().publish((symbol_short!("buy"),), (id, buyer, l.price));
        Self::bump(&env);
        Ok(())
    }

    pub fn get_listing(env: Env, id: u32) -> Option<Listing> {
        let listings: Map<u32, Listing> = env.storage().instance().get(&DataKey::Listings).unwrap();
        listings.get(id)
    }

    // ---------- auctions ----------

    pub fn create_auction(env: Env, seller: Address, id: u32, start_price: i128, duration_secs: u64) -> Result<(), Error> {
        seller.require_auth();
        if start_price <= 0 || duration_secs == 0 {
            return Err(Error::InvalidAmount);
        }
        let mut tokens: Map<u32, Token> = env.storage().instance().get(&DataKey::Tokens).unwrap();
        let mut t = tokens.get(id).ok_or(Error::TokenNotFound)?;
        if t.owner != seller {
            return Err(Error::NotTokenOwner);
        }
        let mut auctions: Map<u32, Auction> = env.storage().instance().get(&DataKey::Auctions).unwrap();
        if auctions.contains_key(id) {
            return Err(Error::AuctionActive);
        }
        let end_time = env.ledger().timestamp() + duration_secs;
        auctions.set(
            id,
            Auction { seller: seller.clone(), start_price, end_time, top_bidder: None, top_bid: 0 },
        );
        t.owner = env.current_contract_address(); // escrow NFT with contract
        tokens.set(id, t);
        env.storage().instance().set(&DataKey::Auctions, &auctions);
        env.storage().instance().set(&DataKey::Tokens, &tokens);
        env.events().publish((symbol_short!("auction"),), (id, seller, start_price, end_time));
        Self::bump(&env);
        Ok(())
    }

    pub fn bid(env: Env, bidder: Address, id: u32, amount: i128) -> Result<(), Error> {
        bidder.require_auth();
        let mut auctions: Map<u32, Auction> = env.storage().instance().get(&DataKey::Auctions).unwrap();
        let mut a = auctions.get(id).ok_or(Error::NoActiveAuction)?;
        if env.ledger().timestamp() >= a.end_time {
            return Err(Error::AuctionEnded);
        }
        if amount <= a.top_bid || amount < a.start_price {
            return Err(Error::BidTooLow);
        }
        if Self::balance_of(env.clone(), bidder.clone()) < amount {
            return Err(Error::InsufficientBalance);
        }
        // refund previous top bidder's escrow
        if let Some(prev) = a.top_bidder.clone() {
            Self::add_balance(&env, &prev, a.top_bid);
        }
        Self::add_balance(&env, &bidder, -amount); // escrow new bid
        a.top_bidder = Some(bidder.clone());
        a.top_bid = amount;
        auctions.set(id, a);
        env.storage().instance().set(&DataKey::Auctions, &auctions);
        env.events().publish((symbol_short!("bid"),), (id, bidder, amount));
        Self::bump(&env);
        Ok(())
    }

    pub fn settle_auction(env: Env, id: u32) -> Result<(), Error> {
        let mut auctions: Map<u32, Auction> = env.storage().instance().get(&DataKey::Auctions).unwrap();
        let a = auctions.get(id).ok_or(Error::NoActiveAuction)?;
        if env.ledger().timestamp() < a.end_time {
            return Err(Error::AuctionNotEnded);
        }
        auctions.remove(id);
        env.storage().instance().set(&DataKey::Auctions, &auctions);
        match a.top_bidder.clone() {
            Some(winner) => {
                let t = Self::get_token(env.clone(), id);
                Self::settle_payment(&env, &t, &a.seller, a.top_bid, None); // funds already escrowed
                Self::set_owner(&env, id, winner.clone());
                env.events().publish((symbol_short!("settle"),), (id, winner, a.top_bid));
            }
            None => {
                Self::set_owner(&env, id, a.seller.clone());
                env.events().publish((symbol_short!("settle"),), (id, a.seller, 0i128));
            }
        }
        Self::bump(&env);
        Ok(())
    }

    pub fn cancel_auction(env: Env, seller: Address, id: u32) -> Result<(), Error> {
        seller.require_auth();
        let mut auctions: Map<u32, Auction> = env.storage().instance().get(&DataKey::Auctions).unwrap();
        let a = auctions.get(id).ok_or(Error::NoActiveAuction)?;
        if a.seller != seller {
            return Err(Error::NotTokenOwner);
        }
        if a.top_bidder.is_some() {
            return Err(Error::HasBids);
        }
        auctions.remove(id);
        env.storage().instance().set(&DataKey::Auctions, &auctions);
        Self::set_owner(&env, id, seller.clone());
        env.events().publish((symbol_short!("unauction"),), (id, seller));
        Self::bump(&env);
        Ok(())
    }

    pub fn get_auction(env: Env, id: u32) -> Option<Auction> {
        let auctions: Map<u32, Auction> = env.storage().instance().get(&DataKey::Auctions).unwrap();
        auctions.get(id)
    }

    // ---------- offers ----------

    pub fn make_offer(env: Env, buyer: Address, id: u32, amount: i128) -> Result<(), Error> {
        buyer.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        Self::get_token(env.clone(), id); // must exist
        if Self::balance_of(env.clone(), buyer.clone()) < amount {
            return Err(Error::InsufficientBalance);
        }
        let mut offers: Map<u32, Map<Address, i128>> =
            env.storage().instance().get(&DataKey::Offers).unwrap();
        let mut per_token = offers.get(id).unwrap_or(Map::new(&env));
        // replacing an existing offer refunds its escrow first
        if let Some(prev) = per_token.get(buyer.clone()) {
            Self::add_balance(&env, &buyer, prev);
        }
        Self::add_balance(&env, &buyer, -amount); // escrow offer
        per_token.set(buyer.clone(), amount);
        offers.set(id, per_token);
        env.storage().instance().set(&DataKey::Offers, &offers);
        env.events().publish((symbol_short!("offer"),), (id, buyer, amount));
        Self::bump(&env);
        Ok(())
    }

    pub fn cancel_offer(env: Env, buyer: Address, id: u32) -> Result<(), Error> {
        buyer.require_auth();
        let mut offers: Map<u32, Map<Address, i128>> =
            env.storage().instance().get(&DataKey::Offers).unwrap();
        let mut per_token = offers.get(id).ok_or(Error::OfferNotFound)?;
        let amount = per_token.get(buyer.clone()).ok_or(Error::OfferNotFound)?;
        per_token.remove(buyer.clone());
        offers.set(id, per_token);
        env.storage().instance().set(&DataKey::Offers, &offers);
        Self::add_balance(&env, &buyer, amount); // refund escrow
        env.events().publish((symbol_short!("unoffer"),), (id, buyer, amount));
        Self::bump(&env);
        Ok(())
    }

    pub fn accept_offer(env: Env, seller: Address, id: u32, buyer: Address) -> Result<(), Error> {
        seller.require_auth();
        let mut offers: Map<u32, Map<Address, i128>> =
            env.storage().instance().get(&DataKey::Offers).unwrap();
        let mut per_token = offers.get(id).ok_or(Error::OfferNotFound)?;
        let amount = per_token.get(buyer.clone()).ok_or(Error::OfferNotFound)?;
        let t = Self::get_token(env.clone(), id);
        if t.owner != seller {
            return Err(Error::NotTokenOwner); // also blocks listed/auctioned NFTs
        }
        per_token.remove(buyer.clone());
        offers.set(id, per_token);
        env.storage().instance().set(&DataKey::Offers, &offers);
        Self::settle_payment(&env, &t, &seller, amount, None); // funds already escrowed
        Self::set_owner(&env, id, buyer.clone());
        env.events().publish((symbol_short!("accept"),), (id, buyer, amount));
        Self::bump(&env);
        Ok(())
    }

    pub fn offer_amount(env: Env, id: u32, buyer: Address) -> i128 {
        let offers: Map<u32, Map<Address, i128>> =
            env.storage().instance().get(&DataKey::Offers).unwrap();
        offers.get(id).and_then(|m| m.get(buyer)).unwrap_or(0)
    }

    pub fn get_offers(env: Env, id: u32) -> Vec<OfferInfo> {
        let offers: Map<u32, Map<Address, i128>> =
            env.storage().instance().get(&DataKey::Offers).unwrap();
        let mut out = Vec::new(&env);
        if let Some(per_token) = offers.get(id) {
            for (buyer, amount) in per_token.iter() {
                out.push_back(OfferInfo { buyer, amount });
            }
        }
        out
    }

    // ---------- internals (not exported) ----------
}

impl Contract {
    fn bump(env: &Env) {
        env.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_EXTEND);
    }

    fn token_addr(env: &Env) -> Address {
        env.storage().instance().get(&DataKey::Token).expect("not initialized")
    }

    fn add_balance(env: &Env, user: &Address, delta: i128) {
        let mut balances: Map<Address, i128> = env.storage().instance().get(&DataKey::Balances).unwrap();
        let bal = balances.get(user.clone()).unwrap_or(0);
        balances.set(user.clone(), bal + delta);
        env.storage().instance().set(&DataKey::Balances, &balances);
    }

    fn set_owner(env: &Env, id: u32, owner: Address) {
        let mut tokens: Map<u32, Token> = env.storage().instance().get(&DataKey::Tokens).unwrap();
        let mut t = tokens.get(id).expect("token exists");
        t.owner = owner;
        tokens.set(id, t);
        env.storage().instance().set(&DataKey::Tokens, &tokens);
    }

    /// Enforced royalty split. `payer` is debited when funds still need to be
    /// collected (fixed-price buy); None when funds were already escrowed by
    /// the contract (winning bids, accepted offers).
    fn settle_payment(env: &Env, t: &Token, seller: &Address, price: i128, payer: Option<Address>) {
        let royalty = price * t.royalty_bps as i128 / BPS_DEN;
        let proceeds = price - royalty;
        if royalty > 0 {
            Self::add_balance(env, &t.creator, royalty); // creator royalty enforced on every sale
        }
        Self::add_balance(env, seller, proceeds);
        if let Some(payer) = payer {
            Self::add_balance(env, &payer, -price);
        }
    }
}

mod test;
