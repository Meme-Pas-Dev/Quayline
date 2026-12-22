// Niveau de protection d'une connexion face à un futur ordinateur quantique, et sa
// description (infobulles de la liste des sessions et de l'explorateur SFTP).

import type { Security } from "./api";
import { t } from "./i18n/index.svelte";

/**
 * « full » : chiffrement et authentifications post-quantiques ; « encryption » :
 * chiffrement seulement (contenu protégé, identités vérifiées de façon classique) ;
 * « classic » : échange de clés classique.
 */
export type QuantumLevel = "full" | "encryption" | "classic";

export function quantumLevel(s: Security): QuantumLevel {
  if (!s.kexPostQuantum) return "classic";
  return s.hostKeyPostQuantum && s.authPostQuantum ? "full" : "encryption";
}

export function quantumLabel(s: Security): string {
  return t(`pq.level.${quantumLevel(s)}`);
}

/** Trois lignes : chiffrement, authentification de l'utilisateur, du serveur. */
export function quantumDetails(s: Security): string {
  const state = (pq: boolean) => t(pq ? "pq.postQuantum" : "pq.classic");
  const auth =
    s.auth === "password" || s.auth === "keyboard-interactive"
      ? t(s.auth === "password" ? "pq.authPassword" : "pq.authCode")
      : t("pq.withKey", { state: state(s.authPostQuantum), algorithm: s.auth });
  return [
    t("pq.encryption", { state: state(s.kexPostQuantum), kex: s.kex }),
    t("pq.yourAuth", { detail: auth }),
    t("pq.serverAuth", { detail: t("pq.withKey", { state: state(s.hostKeyPostQuantum), algorithm: s.hostKey }) }),
  ].join("\n");
}
