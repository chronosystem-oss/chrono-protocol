# Première conversation chiffrée

<!-- doc-languages:start -->
[English](GETTING-STARTED.md) | [日本語](GETTING-STARTED.ja.md) | **Français** | [Español](GETTING-STARTED.es.md) | [العربية](GETTING-STARTED.ar.md) | [简体中文](GETTING-STARTED.zh-Hans.md) | [繁體中文](GETTING-STARTED.zh-Hant.md)

[Documentation](README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](GETTING-STARTED.md) · 2026-10-29

Choisissez iOS, Android ou Web dans examples et préparez un SDK local vérifié. iOS : Apple Silicon/Xcode/XcodeGen ; Android : JDK 17+/Python 3.9+/SDK Android ; Web : Node 22+/WASM généré. Aucun compte réel, relais ou publication nécessaire.

Épinglez directement les clés de deux pairs neufs, puis KeyPackage, Welcome, ciphertext, déchiffrement, réponse et rejet de falsification. N’utilisez pas l’adoption en mémoire comme persistance produit : réalisez une transaction DB/outbox/historique atomique. HTTPS/WSS, autorisation, clés, récupération, rétention et confidentialité des notifications appartiennent à l’application.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

## Exemples et diagrammes communs (originaux)

```mermaid
sequenceDiagram
 participant A as Alice (local)
 participant B as Bob (local)
 A->>B: Directly verify public identity pins
 B->>A: Public KeyPackage
 A->>B: Welcome
 A->>A: Prepare next state and encrypted message
 A->>B: Copy ciphertext only (in-memory relay)
 B->>B: Verify binding, decrypt, adopt ephemeral state
 B->>A: Encrypted reply
 A->>A: Verify reply; reject altered ciphertext
```


## Références

- [Exemple iOS](../examples/ios/README.fr.md)
- [Exemple Android](../examples/android/README.fr.md)
- [Exemple Web](../examples/web/README.fr.md)
- [Utilisation et responsabilités](USAGE.fr.md)
- [Paquets et signatures](PACKAGES.fr.md)
- [Politique de sécurité](../SECURITY.fr.md)
- [Portée des licences](../LICENSE-SCOPE.fr.md)
- [Portée des validations](VALIDATION.fr.md)
- [Critères de publication](RELEASE-GATES.fr.md)
