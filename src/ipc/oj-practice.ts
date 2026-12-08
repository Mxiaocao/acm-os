import { invoke } from "./invoke";

export const ojPlatforms = ["codeforces", "atcoder", "luogu"] as const;
export type OjPlatform = (typeof ojPlatforms)[number];

export interface OjAccount {
  platform: OjPlatform;
  handle: string;
  rating: number | null;
  complete: boolean;
  syncedAt: string;
  revision: string;
  acceptedCount: number;
}

export const listOjAccounts = () => invoke<OjAccount[]>("oj_accounts");
export const syncOjAccount = (platform: OjPlatform, handle: string) =>
  invoke<OjAccount>("sync_oj_account", { input: { platform, handle } });
export const disconnectOjAccount = (platform: OjPlatform, revision: string) =>
  invoke<void>("disconnect_oj_account", { input: { platform, revision } });
