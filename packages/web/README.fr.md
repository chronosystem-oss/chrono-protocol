# API Web/WASM et stockage chiffré

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | **Français** | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../docs/README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](README.md) · 2026-10-29

Après `initialize`, appelez `evaluateSeparate` dans un Worker dédié ; window est refusé. `sealMedia`/`openMedia` utilisent STMEDIA1 compatible natif : secretstream XChaCha20-Poly1305, blocs 1MiB, maximum 10MiB. Clé 32B, contexte 65B, longueur et SHA256 doivent venir d’un manifeste authentifié. Aucun Blob clair avant tous les MAC, FINAL, longueur et EOF validés. Pas d’API Web archive/backup.

BrowserVault utilise AES-256-GCM et IndexedDB par owner/generation. Par défaut la CryptoKey non extractible est persistée ; avec externalKey, elle ne l’est pas et un record de contrôle rejette la mauvaise clé. Exigez AES256, usages encrypt/decrypt et non-extractibilité. Owner vient d’une admission authentifiée. Lisez revision puis state, évaluez, validez état/outbox/historique dans une seule transaction CAS, puis livrez. Suppression de l’outbox après ACK également atomique.

Annulation, échec de stockage et conflit préservent l’ancien état. Revoke détruit clé/enregistrements et garde une tombstone de génération ; ce n’est pas une migration. Close invalide le handle. Limites : record 32MiB, commit 64MiB/256 éléments, listIDs 1000 en ordre lexical, 1000000 records chiffrés par clé. Quota, éviction, récupération, migration et ancre indépendante anti-rollback appartiennent à l’hôte.

Ce n’est pas une isolation matérielle contre XSS, code malveillant du même origin ou vol du profil. Effacement complet JS/Blob/GC/wrappers non garanti. Moteurs Chromium, Firefox et WebKit vérifiés avec Playwright ; produits Safari/Firefox et navigateurs mobiles non vérifiés. Sodium JS 0.8.4/runtime 1.0.22 et notices ISC sont conservés.

La revue ciblée finale a corrigé les échanges de manifeste lors des signatures, les fichiers locaux dans les paquets, les erreurs de lecture et le retour de page Web, ainsi que les frontières d’entrée/nettoyage Android. Les régressions ciblées ont été vérifiées ; cryptographie et performances physiques inchangées n’ont pas été répétées. Les paquets contiennent sept README ; les liens croisés visent le tag source de la même version et fonctionnent une fois ce tag poussé.

Les écritures, créations de clés, révocations et suppressions ACK exigent la durabilité IndexedDB strict ; sinon durability_unavailable. Cela ne garantit pas la protection contre le rollback complet ou la perte du matériel. VaultError.code distingue revision_conflict, stale_generation/closed, quota_exceeded, storage_error/aborted. Une annulation effective utilise cancelled (nom AbortError) ; après le début du commit, le résultat réel prévaut sans exception globale. Après authentification de l’ACK, acknowledgeOutbox({expectedRevision, ids, signal}) supprime atomiquement 1 à 256 identifiants uniques sans modifier le ciphertext de l’état, la révision, l’historique ni le compteur de clé, avec zéro chiffrement. Un conflit exige relecture et rapprochement ; deleteOutbox dans commit reste disponible. Annuler une Task ou interrompre un thread ne stoppe pas MLS synchrone : contrôler génération et CAS avant adoption.

Le code source Rust actuel efface les entrées/sorties du bridge, les corps des opérations d’envoi qu’il possède (Send / SendBound / SendBoundAttachments / SendBoundControl) et les octets partagés à la libération du dernier propriétaire. Le wrapper média efface l’état sodium. Les snapshots vivants conservent leurs octets ; tous les intermédiaires des bibliothèques MLS et de sérialisation ne sont pas garantis effacés. Cette correction n’est pas présumée intégrée à un ancien WASM fourni. MlsError.status identifie le rejet MLS, distinct du TypeError des arguments JS. Après versionchange ou fermeture externe, les lectures/écritures renvoient closed sans recréer implicitement la DB.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

Digest, clé, contexte et longueur attendus viennent d’un manifeste authentifié, jamais du fichier non fiable. Aucun clair avant authentification complète, FINAL, longueur et EOF ; aucun résultat partiel après annulation/échec.

Après un arrêt anormal, une transformation native peut laisser du clair dans `.st-e2ee-<32 hex minuscules>.partial`, dans le répertoire parent privé de destination. Le nom aléatoire reste interne au SDK : aucune correspondance individuelle avec le journal hôte n’est disponible. Pour nettoyer, exclure les nouvelles opérations et établir zéro opération active dans tout ce répertoire physique, pour tous les propriétaires, processus, extensions et workers ; conserver ce verrou jusqu’à la fin. Sinon différer. Ne pas parcourir les répertoires partagés ni supprimer par seul nom. Rapprocher séparément destinations finales et adoption DB avec le journal. Les IDs archive/roster sont opaques, jamais des chemins à concaténer. Les API Web Blob ne fournissent pas ce nettoyage natif. Supprimer uniquement le lien avec unlink : ne jamais écraser, tronquer ou utiliser shred, car un lien physique peut partager l’inode avec une destination déjà publiée. Vérifier un fichier ordinaire sans suivre les liens symboliques, utiliser unlinkat relatif au FD conservé du répertoire parent et ne jamais supprimer récursivement.

## Exemples et diagrammes communs (originaux)

```js
import {initialize,evaluateSeparate,BrowserVault} from '@chronosystem-oss/chrono-protocol';
await initialize();
// Authenticate the owner first. unlockedKey is an app-supplied non-extractable
// AES-256-GCM CryptoKey; its unlock/recovery mechanism belongs to the app.
const vault = await BrowserVault.open({owner:'env1.account.device',generation:1,
  externalKey:unlockedKey});
const revision = await vault.revision(); // Capture BEFORE reading/evaluating.
const current = await vault.read('state');
const prepared = evaluateSeparate(requestJSONBytes,current ?? new Uint8Array());
// For a state-transition operation only (read-only operations return empty state):
await vault.commit({expectedRevision:revision,state:prepared.state,
  outbox:[{id:logicalMessageID,bytes:prepared.metadata}],history:[]});
// Only now may the host send the staged outbox data.
```

```sh
wasm-bindgen .cache/package-target/wasm32-unknown-unknown/release/chrono_protocol_web.wasm \
  --target web --out-dir packages/web/wasm
cd packages/web
npm ci --ignore-scripts
npm test
npm run test:types
npm run test:browser
CHRONO_NATIVE_INTEROP=/absolute/path/to/chrono_mls_interop npm run test:native
CHRONO_NATIVE_MEDIA=/absolute/path/to/chrono_media_interop npm run test:media-native
```


## Références

- [Utilisation et responsabilités](../../docs/USAGE.fr.md)
