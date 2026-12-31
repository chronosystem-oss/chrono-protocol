# Utilisation et responsabilités

<!-- doc-languages:start -->
[English](USAGE.md) | [日本語](USAGE.ja.md) | **Français** | [Español](USAGE.es.md) | [العربية](USAGE.ar.md) | [简体中文](USAGE.zh-Hans.md) | [繁體中文](USAGE.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](USAGE.md) · 2026-12-12

Le SDK fournit KeyPackage/Welcome MLS, messages liés à leur contexte, flux de pièces jointes authentifiés, codecs d’historique et restauration par étapes. Il ne fournit ni politique de groupe arbitraire, ni serveur, Push ou interface de signalement complets. Le Web propose MLS en Worker, STMEDIA1 jusqu’à10MiB et IndexedDB chiffré, sans API d’archive.

L’UI lit la base locale par propriétaire et s’y abonne. Le worker prépare un résultat ; la base valide la révision attendue puis valide atomiquement état/outbox/historique avant envoi. À la réception, elle valide état/déduplication/historique après vérification et déchiffrement, puis seulement publie l’UI et l’ACK. Un conflit exige relecture et réévaluation.

Les appels natifs synchrones restent hors du thread UI. Respectez durée de vie et emprunt des buffers des callbacks, sans exception ni réentrée native. Une restauration reste invisible jusqu’à l’authentification complète et l’activation atomique.

Les clés privées des KeyPackages inutilisés ne sont pas supprimées automatiquement : listez-les avec `inspect_key_packages` et supprimez-les avec `discard_key_packages`. Pour masquer l’expéditeur, `sealed_key_rotate`, `sealed_key_verify`, `seal_envelope` et `open_envelope` enveloppent le message MLS ; les secrets de jusqu’à 3 époques passées sont conservés chacun 7 jours après être devenus passés (horloge de l’appareil). Chaque opération qui écrit l’état supprime d’abord les plus anciens, même sans Commit ; l’époque courante n’est jamais supprimée. Les époques passées d’un état antérieur à cette règle sont supprimées à l’opération suivante.Après ouverture, `wire_routing` renvoie le binding non authentifié qui permet de choisir le groupe ; `receive_bound` l’authentifie ensuite. L’`epoch` de la réponse de `receive_bound` est l’époque courante du groupe après traitement ; elle dépasse celle de l’enveloppe quand une époque passée est lue après un Commit. `sealed_key_rotate` prend la boîte aux lettres de 16 octets et renvoie aussi une nouvelle clé d’accès de 32 octets (`secret`, non conservée) ; la signature de l’identité couvre la boîte, la clé d’accès et la clé d’enveloppe, que `sealed_key_verify` vérifie ensemble. Pour limiter chaque expéditeur, `sealed_token_request` masque 1 à 20 jetons Privacy Pass (RFC 9578, type 0x0002 ; au plus deux clés d’émetteur, RSASSA-PSS SHA-384 de 2048 bits uniquement) et `sealed_token_finalize` transforme les signatures aveugles de l’émetteur en jetons vérifiés. Conservez l’état d’aveuglement (`secret`) sur l’appareil jusqu’à la finalisation. Pour les signalements, chaque message `send_bound` porte une signature de la clé d’identité de l’expéditeur (avec un engagement masquant le corps) ; `receive_bound` la vérifie et renvoie `report_nonce` et `report_signature`. Les destinataires des versions antérieures rejettent ces messages. `send_bound_attachments` et `send_bound_control` ne portent pas d’étiquette et `receive_bound` accepte un texte sans étiquette ; une app qui reçoit des textes dans des enveloppes, dont le relais ne garde aucune trace de livraison, doit mettre à l’écart un texte d’enveloppe sans pièce jointe qui n’a pas `report_nonce` et `report_signature`. Les clés d’enveloppe ne protègent que la couche externe : quiconque obtient plus tard la clé privée d’enveloppe actuelle ou la précédente conservée peut ouvrir les enveloppes capturées pendant leur utilisation et lire le binding de routage, qui désigne les deux credentials (donc l’expéditeur), le fil, le groupe et les identifiants du message ; le corps exige toujours les secrets du groupe MLS. Avec une rotation tous les 30 jours, cette fenêtre atteint environ 60 jours.

Les états renvoyés utilisent le codec compact ; les anciens états JSON restent lisibles. Pour ne pas relire et réécrire toutes les conversations, convertissez une fois avec `state_split` et conservez le noyau, l’inventaire des KeyPackages et chaque groupe dans des lignes chiffrées séparées ; passez dans un conteneur (`STMLSPT1`) le noyau et les seules parties requises, écrivez toutes les parties renvoyées et supprimez les groupes indiqués dans une seule transaction ; une partie manquante échoue de façon fermée. Un appareil peut détenir 2 048 groupes au total (256 avant 1.39.0) ; un état entier atteint sa limite de 32 MiB après quelques centaines de groupes. `group_inspect` (1.39.0) lit l’epoch et le Commit en attente d’un seul groupe à deux membres à partir du noyau et de sa partie.

Depuis 1.2.0, les valeurs OpenMLS d’un état sont stockées sous forme binaire ; 1.2.0 lit les états écrits par les versions antérieures, mais celles-ci ne lisent pas un état écrit par 1.2.0 (leur API native renvoie le statut 8) : ne redonnez jamais un état à une bibliothèque plus ancienne.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

Gardez les entrées jusqu’au retour synchrone et libérez une seule fois le résultat complet d’origine, jamais ses enfants séparément. L’effacement intégral des copies Swift/JVM/JS/GC n’est pas garanti.

Digest, clé, contexte et longueur attendus viennent d’un manifeste authentifié, jamais du fichier non fiable. Aucun clair avant authentification complète, FINAL, longueur et EOF ; aucun résultat partiel après annulation/échec.

Après un arrêt anormal, une transformation native peut laisser du clair dans `.st-e2ee-<32 hex minuscules>.partial`, dans le répertoire parent privé de destination. Le nom aléatoire reste interne au SDK : aucune correspondance individuelle avec le journal hôte n’est disponible. Pour nettoyer, exclure les nouvelles opérations et établir zéro opération active dans tout ce répertoire physique, pour tous les propriétaires, processus, extensions et workers ; conserver ce verrou jusqu’à la fin. Sinon différer. Ne pas parcourir les répertoires partagés ni supprimer par seul nom. Rapprocher séparément destinations finales et adoption DB avec le journal. Les IDs archive/roster sont opaques, jamais des chemins à concaténer. Les API Web Blob ne fournissent pas ce nettoyage natif. Supprimer uniquement le lien avec unlink : ne jamais écraser, tronquer ou utiliser shred, car un lien physique peut partager l’inode avec une destination déjà publiée. Vérifier un fichier ordinaire sans suivre les liens symboliques, utiliser unlinkat relatif au FD conservé du répertoire parent et ne jamais supprimer récursivement.

## Exemples et diagrammes communs (originaux)

```sh
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$PWD/.cache/libsodium/install/lib"
sh scripts/test.sh
```

```mermaid
sequenceDiagram
 participant UI
 participant DB as Owner-scoped local DB
 participant Worker as Native worker
 participant Relay as Authenticated relay
 UI->>DB: Read history and subscribe
 DB->>Worker: Current state + expected revision + bound operation
 Worker-->>DB: Provisional next state and ciphertext
 DB->>DB: Atomically CAS state + outbox + history
 DB-->>UI: Publish committed local change
 DB->>Relay: Deliver committed outbox item
 Relay-->>DB: Receive authenticated envelope
 DB->>Worker: Validate/decrypt using current state
 Worker-->>DB: Provisional result
 DB->>DB: Atomically CAS state + dedup + history
 DB-->>UI: Publish after commit
 DB->>Relay: ACK after durable acceptance
```


## Références

- [Architecture et propriété](ARCHITECTURE.fr.md)
- [Politique de sécurité](../SECURITY.fr.md)
- [Dépendances tierces](../THIRD-PARTY.fr.md)
- [Reproduction sur hôte](REPRODUCE-ACCEPTANCE.fr.md)
- [Intégration Apple](APPLE-CANDIDATE.fr.md)
- [Reproduction mobile](REPRODUCE-MOBILE.fr.md)
- [`apple_module_smoke.swift`](../tests/apple_module_smoke.swift)
- [`Conversation.swift`](../tests/apple-device/Conversation.swift)
- [Contrats JNI Android](ANDROID-BINDING.fr.md)
- [`NativeBridgeProbe.java`](../tests/android/jp/co/chrono/protocol/NativeBridgeProbe.java)
- [`safetap_mls.h`](../core/e2ee-mls/ffi/include/safetap_mls.h)
- [`safetap_e2ee_media.h`](../core/e2ee-media/include/safetap_e2ee_media.h)
- [`c_abi_smoke.c`](../tests/c_abi_smoke.c)
- [`cpp_abi_smoke.cpp`](../tests/cpp_abi_smoke.cpp)
- [Mesures et limites](BENCHMARKS.fr.md)
- [Critères de publication](RELEASE-GATES.fr.md)
- [Paquets et signatures](PACKAGES.fr.md)
