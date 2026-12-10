---
type: definition
kind: property
summary: A feature that one latent of a narrow sparse autoencoder tracks is tracked by several more specific latents in a wider dictionary.
source: "[[chanin2024absorption]]"
locator: "Appendix A.1, Glossary of Terms"
review: draft
---

**Feature splitting** is the property of a pair of sparse autoencoder dictionaries that a feature which one latent tracks in the narrower dictionary is tracked by several more specific latents in the wider one. The latents of the wider dictionary then split the cases in which the single latent fired into parts, each of which is more specific than the original feature.

```quote
A phenomenon in SAEs introduced by Bricken et al. [2], where a SAE latent tracks a general feature in a narrow SAE, but splits into multiple more specific SAE latents in a wider SAE. For instance, a latent tracking "starts with L" in a narrow SAE may split into a latent tracking "starts with capital L" and a latent tracking "starts with lowercase L" in a wider SAE.
```

## Remarks

The glossary quoted here attributes the term to Bricken et al., who introduced it. The source also measures splitting in the Gemma Scope dictionaries, where the 16k-wide dictionary of layer 0 has one latent for tokens that begin with lowercase "l" and one for tokens that begin with uppercase "L", and where the mean number of splits per letter rises with the sparsity of the dictionary (Section 5.3).

Splitting is not by itself a failure of interpretation: the finer latents are still interpretable, and which of the two dictionaries is more useful depends on what the reader wants. It becomes a failure when the more general latent keeps firing on most of its cases and silently does not fire on the rest, which is [[Feature absorption]].
