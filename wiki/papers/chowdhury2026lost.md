---
type: paper
title: "Lost in the Middle at Birth: An Exact Theory of Transformer Position Bias"
authors:
  - Borun D Chowdhury
year: 2026
venue: arXiv preprint
arxiv: "2603.10123"
summary: Derives a U-shaped input-output influence profile at initialization from causal masking and residual connections, and validates it on untrained Qwen2 and GPT-2.
review: draft
---

## What it shows

- Models multi-layer causal attention at random initialization as powers of the Cesàro matrix and derives an exact closed-form continuous influence density: causal masking gives a logarithmic primacy tail, residual connections give an isolated recency spike at the final token, and the middle is suppressed by a factorial factor of order $1/(H-1)!$ for depth $H$ (Sections 3 and 4, Eqs. (1)–(6)).
- Shows that for isotropic Gaussian queries and keys the expected causal softmax is uniform, so rotary position embeddings do not change the U-shape at initialization; the argument is rotational symmetry, validated by a Spearman correlation of 0.99 between RoPE and no-RoPE configurations of a 24-layer Qwen2-0.5B at Step 0 (Sections 4.3 and 5).
- Measures the input-output Jacobian norm of an untrained 24-layer Qwen2-0.5B over 2,048 tokens and finds an asymmetric U-shape matching the derived profile, with Spearman correlation 0.99 and Wasserstein distance 0.02; GPT-2 architectures show the same shape (Section 5, Figure 1 and Appendix H).
- Compares initialization with a pretrained Qwen2-0.5B over 200 NaturalQuestions multi-document QA sequences: pretraining adds sharp localized spikes, including at 300-token document boundaries in chunked contexts, but leaves the macroscopic U-shaped envelope in place; in early training over 100 steps the valley does not rise (Section 6, Figures 2 and 3).
- The paper states that the Jacobian norm is not claimed to measure retrieval accuracy directly, and that the result describes the architectural baseline rather than showing that the bias cannot be overcome by targeted training (Scope and Limitations).

## Limits

The derivation isolates the linear value pathway at initialization, where the score pathway is argued to vanish; the trained network is only observed empirically through the Jacobian and is not bounded in closed form. The empirical validation is on Qwen2-0.5B and GPT-2 architectures, not on retrieval accuracy or multi-document question answering predictions, and the author states that evaluating interventions to overcome the baseline is future work. The paper's claim concerns the input-output Jacobian at initialization and standard pretraining, not the relevance-dependent attention competition in the conjecture.
