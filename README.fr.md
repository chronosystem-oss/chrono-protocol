# Chrono Protocol

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | **Français** | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](docs/README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](README.md) · 2026-12-23

Composants E2EE multiplateformes écrits en Rust. Les messages utilisent MLS (RFC 9420) via OpenMLS, avec une seule suite dont l’échange de clés est hybride ML-KEM-768 + X25519 ; libsodium protège pièces jointes et historiques portables. Aucune nouvelle primitive cryptographique n’est inventée. Les interfaces comprennent C ABI, Swift/SPM, Android JNI/Java AAR et Web Worker/WASM. Les crates Rust s’appellent `chrono-protocol-*` ; les en-têtes C et les fonctions `st_mls_*` gardent leurs noms antérieurs.

Préversion, sans recommandation de production. Aucun audit cryptographique externe indépendant n’a été effectué ; il est facultatif, et des tests réussis ne constituent pas un audit. Le code propre est sous licence MIT ; les licences amont sont conservées. Les comparaisons libsignal et les implémentations de ratchet pairwise sont exclues. Commencez par une conversation fictive, sans compte ni clé réels.

Propriétés et limites : MLS fournit confidentialité persistante et sécurité post-compromission lorsque les membres renouvellent leurs clés. Avec les enveloppes scellées (`seal_envelope`), le relais achemine sans connaître l’expéditeur ; sans elles, il le voit. L’échange de clés hybride vise à empêcher qu’un trafic enregistré aujourd’hui soit déchiffré par un futur ordinateur quantique ; les enveloppes scellées utilisent le même KEM hybride. Les signatures restent classiques (Ed25519), le chiffrement des messages utilise AES-128-GCM (clés de 128 bits, catégorie NIST 1) et les jetons Privacy Pass utilisent RSA aveugle classique (autorisation seulement). Le point de code 0x0010 provient d’un correctif OpenMLS embarqué ; si le brouillon en attribue un autre, cette version cessera d’interopérer avec les implémentations qui le suivent.

La compilation utilise Rust 1.100.1 ; la version minimale déclarée reste 1.91. Une mesure historique unique sur hôte a chiffré environ 100MB en 0.590s et déchiffré en 0.558s, avec 4.25MiB de RSS maximal au chiffrement. Ce n’est ni une garantie du SDK actuel ni un classement face à d’autres produits.

Le 2026-10-30, SafeTap iOS Staging utilise le candidat SPM local : 32 tests ciblés réussis, aucun ignoré, sur iOS 26.5 Simulator. Le smoke SDK et le relais chiffré du même paquet SPM ont réussi sur deux iPhone. Le chat Staging normal a aussi réussi dans les deux sens via le serveur : quatre tests UI, rendu chez le destinataire et contrôle ciblé des chiffrés/ACK. La couverture complète UI/Push/Files et l’adoption en production restent non vérifiées.

Le 23/12/2026 : 14 cas de vecteurs officiels du groupe de travail MLS (16 fichiers, suites 0x0001 à 0x0003) et interopérabilité avec OpenMLS 0.10.0 non modifié et mls-rs 0.58.2 sur la suite 0x0010. Un groupe roster de 10 000 membres a été vérifié sur hôte avec des limites relevées ; les 9 999 membres invités ont tous rejoint, déchiffré et obtenu les mêmes clés. Aucun vecteur officiel n’existe pour 0x0010 ; ce n’est ni une preuve de sécurité ni un audit. La bibliothèque et les paquets acceptent 1 000 membres.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

Préversion sans recommandation de production. Audit externe facultatif et non effectué ; revue interne, défauts, validation, licences et signalement privé restent requis. Publication source et distribution formelle sont séparées.

## Exemples et diagrammes communs (originaux)

```sh
python3 scripts/verify_extraction.py
python3 -m unittest discover -s scripts/tests -v
for crate in e2ee-protocol e2ee-ratchet-contract e2ee-mls e2ee-media; do
  cargo metadata --locked --offline --format-version 1 \
    --manifest-path "core/$crate/Cargo.toml" > /dev/null
done
```

```sh
python3 scripts/build_sodium_host.py
export SAFETAP_SODIUM_LIB_DIR="$PWD/.cache/libsodium/install/lib"
sh scripts/test.sh
```


## Références

- [Exemples d’apprentissage](examples/README.fr.md)
- [Utilisation et responsabilités](docs/USAGE.fr.md)
- [Portée des licences](LICENSE-SCOPE.fr.md)
- [Mesures et limites](docs/BENCHMARKS.fr.md)
- [Paquets et signatures](docs/PACKAGES.fr.md)
- [`PACKAGES.ja.md`](docs/PACKAGES.ja.md)
- [`SOURCE-MANIFEST.json`](provenance/SOURCE-MANIFEST.json)
- [Architecture et propriété](docs/ARCHITECTURE.fr.md)
- [Intégration Apple](docs/APPLE-CANDIDATE.fr.md)
- [Contrats JNI Android](docs/ANDROID-BINDING.fr.md)
- [Reproduction sur hôte](docs/REPRODUCE-ACCEPTANCE.fr.md)
- [Reproduction mobile](docs/REPRODUCE-MOBILE.fr.md)
- [`MLS-ALL-MEMBERS-20261223.json`](provenance/MLS-ALL-MEMBERS-20261223.json)
- [`MLS-EVIDENCE-1.38.1-20261224.json`](provenance/MLS-EVIDENCE-1.38.1-20261224.json)
- [Portée des validations](docs/VALIDATION.fr.md)
- [Critères de publication](docs/RELEASE-GATES.fr.md)
- [Organisation et publication](docs/LAYOUT.fr.md)
- [Politique de sécurité](SECURITY.fr.md)
- [Contribuer](CONTRIBUTING.fr.md)
- [Politique de revue](docs/RELEASE-REVIEW-POLICY.fr.md)
- [`LICENSE`](LICENSE)
- [`LICENSE.ja.md`](LICENSE.ja.md)
- [Dépendances tierces](THIRD-PARTY.fr.md)
- [Notices et offre de sources](docs/DISTRIBUTION-NOTICES.fr.md)
