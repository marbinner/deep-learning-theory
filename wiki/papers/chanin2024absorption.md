---
type: paper
title: "A is for Absorption: Studying Feature Splitting and Absorption in Sparse Autoencoders"
authors: [David Chanin, James Wilken-Smith, Tomáš Dulka, Hardik Bhatnagar, Satvik Golechha, Joseph Bloom]
year: 2024
venue: "Conference on Neural Information Processing Systems (NeurIPS), 2025"
arxiv: "2409.14507"
summary: Shows that sparse autoencoders trained on hierarchical features learn latents that fail to fire where they should, a failure the paper calls feature absorption, and measures it in hundreds of language-model sparse autoencoders.
review: draft
---

## What it shows

- Defines feature splitting, as Bricken et al. describe it, and feature absorption: a latent that appears to track an interpretable feature but has arbitrary exceptions where a more specific latent fires instead (Appendix A.1; absorption is introduced in Section 1).
- In a toy model with four orthogonal features, of which one fires only when another fires, an SAE with four latents learns an absorbing solution, while with independent features it recovers each feature with one latent (Section 3).
- Proves, for a two-feature hierarchy and a one-parameter family of encoder and decoder weights, that increasing absorption leaves reconstruction exact and strictly lowers the sparsity loss whenever the child fires with nonzero probability (Appendix A.2).
- In Gemma Scope SAEs on Gemma-2-2B, finds a latent that tracks "starts with S" but does not fire on the token `_short`, where a token-aligned "short" latent fires and causally carries the first-letter information (Section 5.2).
- Defines a feature absorption rate from ablation effects and reports that it is higher for wider and sparser SAEs, across Gemma Scope 16k and 65k SAEs and in L1 SAEs trained on Qwen2 0.5B and Llama 3.2 1B and TopK SAEs on Llama 3.2 1B (Section 5.3, Figure 9).

## Limits

The absorption metric needs an ablation experiment on a single-token task, so it is applied to layers 0 to 17 of Gemma-2-2B, before attention moves the first-letter information to the prediction token; the paper says absorption probably occurs at later layers too but is not measured there. The metric counts a case only when one latent dominates the ablation effect and the main latents do not fire at all, so the paper calls it a conservative under-estimate. The experiments are on one task, predicting the first letter of a token, and the theoretical result is for a particular one-parameter family of weights, not for the minimizer of the SAE loss.
