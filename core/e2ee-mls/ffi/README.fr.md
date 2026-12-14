# ABI C MLS

<!-- doc-languages:start -->
[English](README.md) | [日本語](README.ja.md) | **Français** | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../../docs/README.fr.md)
<!-- doc-languages:end -->

> Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.

[Référence anglaise](README.md) · 2026-10-29

`st_mls_evaluate` est un appel synchrone JSON UTF-8 ; `st_mls_evaluate_separate` sépare metadata sans état et snapshot secret. Libérez exactement une fois l’allocation complète d’origine avec `st_mls_free`/`st_mls_free_separate`, jamais les enfants séparément. safetap_mls.h définit limites/statuts.

Réussir n’autorise pas l’adoption. merge/clear suivent protocole authentifié et réconciliation durable. C/C++ et corpus borné sont des fixtures publiques, pas des API de signature arbitraire ou d’enrôlement produit.

Depuis la version 1.4.0, `st_mls_evaluate_message` reçoit le corps ou le chiffré dans un tampon distinct. En cas de succès, le tableau vide wire ou plaintext désigne le contenu de payload. Libérez le résultat entier une seule fois avec `st_mls_free_message`.

## Contrats et précautions

Les résultats sont provisoires. Authentifiez compte/appareil et clés du pair ; contrôlez owner/generation/révision CAS et validez atomiquement état chiffré/outbox/historique avant envoi, UI ou ACK. Un conflit exige relecture/réévaluation. Un état vide ne remplace rien, il ne supprime pas. Ne journalisez ni secret ni clair ; exécutez le natif hors UI.

Gardez les entrées jusqu’au retour synchrone et libérez une seule fois le résultat complet d’origine, jamais ses enfants séparément. L’effacement intégral des copies Swift/JVM/JS/GC n’est pas garanti.

## Références

- [Utilisation et responsabilités](../../../docs/USAGE.fr.md)
- [Architecture et propriété](../../../docs/ARCHITECTURE.fr.md)
- [Portée des validations](../../../docs/VALIDATION.fr.md)
- [`safetap_mls.h`](include/safetap_mls.h)
- [`c_abi_smoke.c`](../../../tests/c_abi_smoke.c)
- [`cpp_abi_smoke.cpp`](../../../tests/cpp_abi_smoke.cpp)
- [`bounded_corpus.py`](bounded_corpus.py)
