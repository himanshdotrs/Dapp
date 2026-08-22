import { Buffer } from "buffer";
import { Address } from "@stellar/stellar-sdk";
import {
  AssembledTransaction,
  Client as ContractClient,
  ClientOptions as ContractClientOptions,
  MethodOptions,
  Result,
  Spec as ContractSpec,
} from "@stellar/stellar-sdk/contract";
import type {
  u32,
  i32,
  u64,
  i64,
  u128,
  i128,
  u256,
  i256,
  Option,
  Timepoint,
  Duration,
} from "@stellar/stellar-sdk/contract";
export * from "@stellar/stellar-sdk";
export * as contract from "@stellar/stellar-sdk/contract";
export * as rpc from "@stellar/stellar-sdk/rpc";

if (typeof window !== "undefined") {
  //@ts-ignore Buffer exists
  window.Buffer = window.Buffer || Buffer;
}


export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBXKBNPRSR4DFU6RRCF4QR2PX57T52SVGTXVZV75LZNWSAA4ANPBQHSH",
  }
} as const

export const Errors = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"RoyaltyTooHigh"},
  4: {message:"InvalidAmount"},
  5: {message:"TokenNotFound"},
  6: {message:"NotTokenOwner"},
  7: {message:"AlreadyListed"},
  8: {message:"NotListed"},
  9: {message:"AuctionActive"},
  10: {message:"NoActiveAuction"},
  11: {message:"AuctionNotEnded"},
  12: {message:"AuctionEnded"},
  13: {message:"BidTooLow"},
  14: {message:"HasBids"},
  15: {message:"InsufficientBalance"},
  16: {message:"OfferNotFound"}
}


export interface Token {
  creator: string;
  owner: string;
  royalty_bps: u32;
  uri: string;
}


export interface Auction {
  end_time: u64;
  seller: string;
  start_price: i128;
  top_bid: i128;
  top_bidder: Option<string>;
}

export type DataKey = {tag: "Token", values: void} | {tag: "Balances", values: void} | {tag: "Tokens", values: void} | {tag: "Listings", values: void} | {tag: "Auctions", values: void} | {tag: "Offers", values: void} | {tag: "Supply", values: void};


export interface Listing {
  price: i128;
  seller: string;
}


export interface OfferInfo {
  amount: i128;
  buyer: string;
}

export interface Client {
  /**
   * Construct and simulate a bid transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  bid: ({bidder, id, amount}: {bidder: string, id: u32, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a buy transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  buy: ({buyer, id}: {buyer: string, id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a init transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  init: ({token}: {token: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a list transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  list: ({seller, id, price}: {seller: string, id: u32, price: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a mint transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  mint: ({creator, uri, royalty_bps}: {creator: string, uri: string, royalty_bps: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u32>>>

  /**
   * Construct and simulate a deposit transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  deposit: ({from, amount}: {from: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a transfer transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  transfer: ({from, to, id}: {from: string, to: string, id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a withdraw transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  withdraw: ({to, amount}: {to: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_token transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_token: ({id}: {id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Token>>

  /**
   * Construct and simulate a balance_of transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  balance_of: ({user}: {user: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_offers transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_offers: ({id}: {id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Array<OfferInfo>>>

  /**
   * Construct and simulate a make_offer transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  make_offer: ({buyer, id, amount}: {buyer: string, id: u32, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_auction transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_auction: ({id}: {id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Option<Auction>>>

  /**
   * Construct and simulate a get_listing transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_listing: ({id}: {id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Option<Listing>>>

  /**
   * Construct and simulate a accept_offer transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  accept_offer: ({seller, id, buyer}: {seller: string, id: u32, buyer: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a cancel_offer transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  cancel_offer: ({buyer, id}: {buyer: string, id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a offer_amount transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  offer_amount: ({id, buyer}: {id: u32, buyer: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a total_supply transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  total_supply: (options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a cancel_auction transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  cancel_auction: ({seller, id}: {seller: string, id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a cancel_listing transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  cancel_listing: ({seller, id}: {seller: string, id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a create_auction transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  create_auction: ({seller, id, start_price, duration_secs}: {seller: string, id: u32, start_price: i128, duration_secs: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a settle_auction transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  settle_auction: ({id}: {id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a tokens_by_owner transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  tokens_by_owner: ({owner}: {owner: string}, options?: MethodOptions) => Promise<AssembledTransaction<Array<u32>>>

}
export class Client extends ContractClient {
  static async deploy<T = Client>(
    /** Options for initializing a Client as well as for calling a method, with extras specific to deploying. */
    options: MethodOptions &
      Omit<ContractClientOptions, "contractId"> & {
        /** The hash of the Wasm blob, which must already be installed on-chain. */
        wasmHash: Buffer | string;
        /** Salt used to generate the contract's ID. Passed through to {@link Operation.createCustomContract}. Default: random. */
        salt?: Buffer | Uint8Array;
        /** The format used to decode `wasmHash`, if it's provided as a string. */
        format?: "hex" | "base64";
      }
  ): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(null, options)
  }
  constructor(public readonly options: ContractClientOptions) {
    super(
      new ContractSpec([ "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAEAAAAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAABAAAAAAAAAA5Ob3RJbml0aWFsaXplZAAAAAAAAgAAAAAAAAAOUm95YWx0eVRvb0hpZ2gAAAAAAAMAAAAAAAAADUludmFsaWRBbW91bnQAAAAAAAAEAAAAAAAAAA1Ub2tlbk5vdEZvdW5kAAAAAAAABQAAAAAAAAANTm90VG9rZW5Pd25lcgAAAAAAAAYAAAAAAAAADUFscmVhZHlMaXN0ZWQAAAAAAAAHAAAAAAAAAAlOb3RMaXN0ZWQAAAAAAAAIAAAAAAAAAA1BdWN0aW9uQWN0aXZlAAAAAAAACQAAAAAAAAAPTm9BY3RpdmVBdWN0aW9uAAAAAAoAAAAAAAAAD0F1Y3Rpb25Ob3RFbmRlZAAAAAALAAAAAAAAAAxBdWN0aW9uRW5kZWQAAAAMAAAAAAAAAAlCaWRUb29Mb3cAAAAAAAANAAAAAAAAAAdIYXNCaWRzAAAAAA4AAAAAAAAAE0luc3VmZmljaWVudEJhbGFuY2UAAAAADwAAAAAAAAANT2ZmZXJOb3RGb3VuZAAAAAAAABA=",
        "AAAAAQAAAAAAAAAAAAAABVRva2VuAAAAAAAABAAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAAAAAAVvd25lcgAAAAAAABMAAAAAAAAAC3JveWFsdHlfYnBzAAAAAAQAAAAAAAAAA3VyaQAAAAAQ",
        "AAAAAQAAAAAAAAAAAAAAB0F1Y3Rpb24AAAAABQAAAAAAAAAIZW5kX3RpbWUAAAAGAAAAAAAAAAZzZWxsZXIAAAAAABMAAAAAAAAAC3N0YXJ0X3ByaWNlAAAAAAsAAAAAAAAAB3RvcF9iaWQAAAAACwAAAAAAAAAKdG9wX2JpZGRlcgAAAAAD6AAAABM=",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAABwAAAAAAAAAAAAAABVRva2VuAAAAAAAAAAAAAAAAAAAIQmFsYW5jZXMAAAAAAAAAAAAAAAZUb2tlbnMAAAAAAAAAAAAAAAAACExpc3RpbmdzAAAAAAAAAAAAAAAIQXVjdGlvbnMAAAAAAAAAAAAAAAZPZmZlcnMAAAAAAAAAAAAAAAAABlN1cHBseQAA",
        "AAAAAQAAAAAAAAAAAAAAB0xpc3RpbmcAAAAAAgAAAAAAAAAFcHJpY2UAAAAAAAALAAAAAAAAAAZzZWxsZXIAAAAAABM=",
        "AAAAAQAAAAAAAAAAAAAACU9mZmVySW5mbwAAAAAAAAIAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAFYnV5ZXIAAAAAAAAT",
        "AAAAAAAAAAAAAAADYmlkAAAAAAMAAAAAAAAABmJpZGRlcgAAAAAAEwAAAAAAAAACaWQAAAAAAAQAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAAAgAAAAM=",
        "AAAAAAAAAAAAAAADYnV5AAAAAAIAAAAAAAAABWJ1eWVyAAAAAAAAEwAAAAAAAAACaWQAAAAAAAQAAAABAAAD6QAAAAIAAAAD",
        "AAAAAAAAAAAAAAAEaW5pdAAAAAEAAAAAAAAABXRva2VuAAAAAAAAEwAAAAEAAAPpAAAAAgAAAAM=",
        "AAAAAAAAAAAAAAAEbGlzdAAAAAMAAAAAAAAABnNlbGxlcgAAAAAAEwAAAAAAAAACaWQAAAAAAAQAAAAAAAAABXByaWNlAAAAAAAACwAAAAEAAAPpAAAAAgAAAAM=",
        "AAAAAAAAAAAAAAAEbWludAAAAAMAAAAAAAAAB2NyZWF0b3IAAAAAEwAAAAAAAAADdXJpAAAAABAAAAAAAAAAC3JveWFsdHlfYnBzAAAAAAQAAAABAAAD6QAAAAQAAAAD",
        "AAAAAAAAAAAAAAAHZGVwb3NpdAAAAAACAAAAAAAAAARmcm9tAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAQAAA+kAAAACAAAAAw==",
        "AAAAAAAAAAAAAAAIdHJhbnNmZXIAAAADAAAAAAAAAARmcm9tAAAAEwAAAAAAAAACdG8AAAAAABMAAAAAAAAAAmlkAAAAAAAEAAAAAQAAA+kAAAACAAAAAw==",
        "AAAAAAAAAAAAAAAId2l0aGRyYXcAAAACAAAAAAAAAAJ0bwAAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAQAAA+kAAAACAAAAAw==",
        "AAAAAAAAAAAAAAAJZ2V0X3Rva2VuAAAAAAAAAQAAAAAAAAACaWQAAAAAAAQAAAABAAAH0AAAAAVUb2tlbgAAAA==",
        "AAAAAAAAAAAAAAAKYmFsYW5jZV9vZgAAAAAAAQAAAAAAAAAEdXNlcgAAABMAAAABAAAACw==",
        "AAAAAAAAAAAAAAAKZ2V0X29mZmVycwAAAAAAAQAAAAAAAAACaWQAAAAAAAQAAAABAAAD6gAAB9AAAAAJT2ZmZXJJbmZvAAAA",
        "AAAAAAAAAAAAAAAKbWFrZV9vZmZlcgAAAAAAAwAAAAAAAAAFYnV5ZXIAAAAAAAATAAAAAAAAAAJpZAAAAAAABAAAAAAAAAAGYW1vdW50AAAAAAALAAAAAQAAA+kAAAACAAAAAw==",
        "AAAAAAAAAAAAAAALZ2V0X2F1Y3Rpb24AAAAAAQAAAAAAAAACaWQAAAAAAAQAAAABAAAD6AAAB9AAAAAHQXVjdGlvbgA=",
        "AAAAAAAAAAAAAAALZ2V0X2xpc3RpbmcAAAAAAQAAAAAAAAACaWQAAAAAAAQAAAABAAAD6AAAB9AAAAAHTGlzdGluZwA=",
        "AAAAAAAAAAAAAAAMYWNjZXB0X29mZmVyAAAAAwAAAAAAAAAGc2VsbGVyAAAAAAATAAAAAAAAAAJpZAAAAAAABAAAAAAAAAAFYnV5ZXIAAAAAAAATAAAAAQAAA+kAAAACAAAAAw==",
        "AAAAAAAAAAAAAAAMY2FuY2VsX29mZmVyAAAAAgAAAAAAAAAFYnV5ZXIAAAAAAAATAAAAAAAAAAJpZAAAAAAABAAAAAEAAAPpAAAAAgAAAAM=",
        "AAAAAAAAAAAAAAAMb2ZmZXJfYW1vdW50AAAAAgAAAAAAAAACaWQAAAAAAAQAAAAAAAAABWJ1eWVyAAAAAAAAEwAAAAEAAAAL",
        "AAAAAAAAAAAAAAAMdG90YWxfc3VwcGx5AAAAAAAAAAEAAAAE",
        "AAAAAAAAAAAAAAAOY2FuY2VsX2F1Y3Rpb24AAAAAAAIAAAAAAAAABnNlbGxlcgAAAAAAEwAAAAAAAAACaWQAAAAAAAQAAAABAAAD6QAAAAIAAAAD",
        "AAAAAAAAAAAAAAAOY2FuY2VsX2xpc3RpbmcAAAAAAAIAAAAAAAAABnNlbGxlcgAAAAAAEwAAAAAAAAACaWQAAAAAAAQAAAABAAAD6QAAAAIAAAAD",
        "AAAAAAAAAAAAAAAOY3JlYXRlX2F1Y3Rpb24AAAAAAAQAAAAAAAAABnNlbGxlcgAAAAAAEwAAAAAAAAACaWQAAAAAAAQAAAAAAAAAC3N0YXJ0X3ByaWNlAAAAAAsAAAAAAAAADWR1cmF0aW9uX3NlY3MAAAAAAAAGAAAAAQAAA+kAAAACAAAAAw==",
        "AAAAAAAAAAAAAAAOc2V0dGxlX2F1Y3Rpb24AAAAAAAEAAAAAAAAAAmlkAAAAAAAEAAAAAQAAA+kAAAACAAAAAw==",
        "AAAAAAAAAAAAAAAPdG9rZW5zX2J5X293bmVyAAAAAAEAAAAAAAAABW93bmVyAAAAAAAAEwAAAAEAAAPqAAAABA==" ]),
      options
    )
  }
  public readonly fromJSON = {
    bid: this.txFromJSON<Result<void>>,
        buy: this.txFromJSON<Result<void>>,
        init: this.txFromJSON<Result<void>>,
        list: this.txFromJSON<Result<void>>,
        mint: this.txFromJSON<Result<u32>>,
        deposit: this.txFromJSON<Result<void>>,
        transfer: this.txFromJSON<Result<void>>,
        withdraw: this.txFromJSON<Result<void>>,
        get_token: this.txFromJSON<Token>,
        balance_of: this.txFromJSON<i128>,
        get_offers: this.txFromJSON<Array<OfferInfo>>,
        make_offer: this.txFromJSON<Result<void>>,
        get_auction: this.txFromJSON<Option<Auction>>,
        get_listing: this.txFromJSON<Option<Listing>>,
        accept_offer: this.txFromJSON<Result<void>>,
        cancel_offer: this.txFromJSON<Result<void>>,
        offer_amount: this.txFromJSON<i128>,
        total_supply: this.txFromJSON<u32>,
        cancel_auction: this.txFromJSON<Result<void>>,
        cancel_listing: this.txFromJSON<Result<void>>,
        create_auction: this.txFromJSON<Result<void>>,
        settle_auction: this.txFromJSON<Result<void>>,
        tokens_by_owner: this.txFromJSON<Array<u32>>
  }
}