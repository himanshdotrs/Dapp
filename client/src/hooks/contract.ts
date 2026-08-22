"use client";

import { useCallback, useEffect, useState } from "react";
import { Client, Errors, networks } from "contract";
import type {
  AssembledTransaction,
  Auction,
  Listing,
  OfferInfo,
  Result,
  Token,
} from "contract";

const RPC_URL = "https://soroban-testnet.stellar.org";
export const NETWORK_PASSPHRASE = networks.testnet.networkPassphrase;
export const CONTRACT_ADDRESS = networks.testnet.contractId;

/** 1 XLM in stroops */
export const STROOP = 1_000_000n;

type FreighterApi = typeof import("@stellar/freighter-api");

async function freighter(): Promise<FreighterApi> {
  return import("@stellar/freighter-api");
}

// ---------------------------------------------------------------- wallet

export function useWallet() {
  const [address, setAddress] = useState<string | null>(null);
  const [connecting, setConnecting] = useState(false);
  const [installed, setInstalled] = useState(true);

  useEffect(() => {
    (async () => {
      try {
        const f = await freighter();
        const conn = await f.isConnected();
        if (!conn.isConnected) {
          setInstalled(false);
          return;
        }
        // restore previous session without prompting
        const allowed = await f.isAllowed();
        if (allowed.isAllowed) {
          const { address: a } = await f.getAddress();
          if (a) setAddress(a);
        }
      } catch {
        setInstalled(false);
      }
    })();
  }, []);

  const connect = useCallback(async () => {
    setConnecting(true);
    try {
      const f = await freighter();
      const { address: a } = await f.requestAccess();
      if (a) setAddress(a);
    } finally {
      setConnecting(false);
    }
  }, []);

  const disconnect = useCallback(() => setAddress(null), []);

  return { address, connecting, installed, connect, disconnect };
}

// ---------------------------------------------------------------- client

function getClient(address?: string | null): Client {
  return new Client({
    networkPassphrase: NETWORK_PASSPHRASE,
    contractId: CONTRACT_ADDRESS,
    rpcUrl: RPC_URL,
    publicKey: address ?? undefined,
    signTransaction: async (xdr, opts) => {
      const f = await freighter();
      return f.signTransaction(xdr, {
        address: opts?.address ?? address ?? undefined,
        networkPassphrase: opts?.networkPassphrase ?? NETWORK_PASSPHRASE,
      });
    },
  });
}

/** Run a read-only contract call and return its parsed result. */
async function read<T>(
  call: (c: Client) => Promise<AssembledTransaction<T>>,
): Promise<T> {
  const tx = await call(getClient());
  return tx.result;
}

/** Simulate → Freighter-sign → submit → wait for inclusion; unwrap Result. */
async function send<T>(
  caller: string,
  call: (c: Client) => Promise<AssembledTransaction<Result<T>>>,
): Promise<T> {
  const c = getClient(caller);
  c.options.publicKey = caller;
  let tx: AssembledTransaction<Result<T>>;
  try {
    tx = await call(c);
  } catch (e) {
    throw new ContractError(friendlyError(e));
  }
  const sent = await tx.signAndSend();
  const r = sent.result;
  if (r && typeof r === "object" && "isOk" in r) {
    if (r.isOk()) return r.unwrap() as T;
    throw new ContractError(friendlyError(r.unwrapErr()));
  }
  return undefined as T;
}

export class ContractError extends Error {}

/** Map raw Soroban host errors to friendly messages. */
export function friendlyError(e: unknown): string {
  const msg = e instanceof Error ? e.message : String(e);
  const m = msg.match(/Error\(Contract, #(\d+)\)/);
  if (m && Errors[Number(m[1]) as keyof typeof Errors]) {
    return Errors[Number(m[1]) as keyof typeof Errors].message;
  }
  if (/wallet|freighter|extension/i.test(msg)) return msg;
  return msg.replace(/^Error\(?/, "").slice(0, 200);
}

// ---------------------------------------------------------------- reads

import type { Auction, Listing, OfferInfo, Token } from "contract";

export async function fetchBalance(user: string): Promise<bigint> {
  return read((c) => c.balance_of({ user }));
}
export async function fetchTotalSupply(): Promise<number> {
  return read((c) => c.total_supply());
}
export async function fetchToken(id: number): Promise<Token> {
  return read((c) => c.get_token({ id }));
}
export async function fetchTokensByOwner(owner: string): Promise<number[]> {
  return read((c) => c.tokens_by_owner({ owner }));
}
export async function fetchListing(id: number): Promise<Listing | undefined> {
  return read((c) => c.get_listing({ id }));
}
export async function fetchAuction(id: number): Promise<Auction | undefined> {
  return read((c) => c.get_auction({ id }));
}
export async function fetchOffers(id: number): Promise<OfferInfo[]> {
  return read((c) => c.get_offers({ id }));
}
export async function fetchOfferAmount(
  id: number,
  buyer: string,
): Promise<bigint> {
  return read((c) => c.offer_amount({ id, buyer }));
}

/** Full market state for ids 1..=supply. */
export interface ItemState {
  id: number;
  token?: Token;
  listing?: Listing;
  auction?: Auction;
  offers: OfferInfo[];
}

export async function fetchAllItems(supply: number): Promise<ItemState[]> {
  const ids = Array.from({ length: supply }, (_, i) => i + 1);
  const items = await Promise.all(
    ids.map(async (id): Promise<ItemState> => {
      const [token, listing, auction, offers] = await Promise.all([
        fetchToken(id).catch(() => undefined),
        fetchListing(id).catch(() => undefined),
        fetchAuction(id).catch(() => undefined),
        fetchOffers(id).catch(() => []),
      ]);
      return { id, token, listing, auction, offers };
    }),
  );
  return items.reverse(); // newest first
}

// ---------------------------------------------------------------- writes

export async function doDeposit(caller: string, stroops: bigint) {
  return send(caller, (c) => c.deposit({ from: caller, amount: stroops }));
}
export async function doWithdraw(caller: string, stroops: bigint) {
  return send(caller, (c) => c.withdraw({ to: caller, amount: stroops }));
}
export async function doMint(
  caller: string,
  uri: string,
  royaltyBps: number,
): Promise<number> {
  return send(caller, (c) =>
    c.mint({ creator: caller, uri, royalty_bps: royaltyBps }),
  );
}
export async function doTransfer(
  caller: string,
  to: string,
  id: number,
) {
  return send(caller, (c) => c.transfer({ from: caller, to, id }));
}
export async function doList(caller: string, id: number, priceStroops: bigint) {
  return send(caller, (c) => c.list({ seller: caller, id, price: priceStroops }));
}
export async function doCancelListing(caller: string, id: number) {
  return send(caller, (c) => c.cancel_listing({ seller: caller, id }));
}
export async function doBuy(caller: string, id: number) {
  return send(caller, (c) => c.buy({ buyer: caller, id }));
}
export async function doCreateAuction(
  caller: string,
  id: number,
  startPriceStroops: bigint,
  durationSecs: bigint,
) {
  return send(caller, (c) =>
    c.create_auction({
      seller: caller,
      id,
      start_price: startPriceStroops,
      duration_secs: durationSecs,
    }),
  );
}
export async function doBid(
  caller: string,
  id: number,
  amountStroops: bigint,
) {
  return send(caller, (c) => c.bid({ bidder: caller, id, amount: amountStroops }));
}
export async function doSettleAuction(id: number) {
  // permissionless — anyone can settle an ended auction
  return send(FAKE_ACCOUNT, (c) => c.settle_auction({ id }));
}
export async function doCancelAuction(caller: string, id: number) {
  return send(caller, (c) => c.cancel_auction({ seller: caller, id }));
}
export async function doMakeOffer(
  caller: string,
  id: number,
  amountStroops: bigint,
) {
  return send(caller, (c) => c.make_offer({ buyer: caller, id, amount: amountStroops }));
}
export async function doCancelOffer(caller: string, id: number) {
  return send(caller, (c) => c.cancel_offer({ buyer: caller, id }));
}
export async function doAcceptOffer(
  caller: string,
  id: number,
  buyer: string,
) {
  return send(caller, (c) => c.accept_offer({ seller: caller, id, buyer }));
}
