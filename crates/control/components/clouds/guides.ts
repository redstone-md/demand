import type { CloudProvider } from "@volt/api";
import { KeyRound, Power, ShieldCheck, UserPlus, type LucideIcon } from "lucide-react";

/** The steps to create a key in each cloud, in order; their texts are under `clouds.add.<provider>.steps`. */
export const CLOUD_GUIDES: Record<CloudProvider, { id: string; icon: LucideIcon }[]> = {
  aws: [
    { id: "user", icon: UserPlus },
    { id: "policy", icon: ShieldCheck },
    { id: "key", icon: KeyRound },
  ],
  gcp: [
    { id: "api", icon: Power },
    { id: "user", icon: UserPlus },
    { id: "roles", icon: ShieldCheck },
    { id: "key", icon: KeyRound },
  ],
};
