---
type: paper
title: "Mamba: Linear-Time Sequence Modeling with Selective State Spaces"
authors: ["Albert Gu", "Tri Dao"]
year: 2024
venue: "Conference on Language Modeling (COLM 2024)"
arxiv: "2312.00752"
summary: Introduces selective state space models, whose parameters depend on the input, a hardware-aware scan that computes them, and the Mamba architecture without attention or feed-forward blocks.
review: draft
---

## What it shows

- **A selection mechanism makes an SSM's parameters input-dependent** (Section 3.2, Algorithm 2): the step size and the input and output parameters become functions of the input at each position instead of constants, so the model is time-varying and cannot be computed as a global convolution.
- **The selective SSM is computed with a hardware-aware scan** (Section 3.3): the recurrence is run with a parallel scan, with the expanded state materialized only in the fast memory of the accelerator and recomputed in the backward pass, so that time and memory grow linearly in the sequence length.
- **The Mamba block merges the SSM block with the MLP block and is stacked homogeneously** (Section 3.4, Figure 3): the model dimension is expanded by a factor `E`, the selective SSM stands in a branch gated by the SiLU activation, and blocks are interleaved with normalization and residual connections; the paper fixes `E = 2` in its experiments.
- **Discretized selection contains RNN gating as a special case** (Theorem 1, Section 3.5.1): with a state dimension of one, the state matrix `-1`, the input parameter `1`, the step-size map `s_Δ = Linear(x)` and the map `τ_Δ = softplus`, the zero-order-hold discretized selective recurrence is a gated linear recurrence whose gate is the sigmoid of a linear map of the input.
- **Mamba improves on Transformers and prior SSMs empirically** (Section 4): on selective copying and induction heads it extrapolates to sequences beyond a million tokens (Section 4.1), it improves on prior models on DNA and audio (Sections 4.3 and 4.4), and its 2.8B-parameter language model generally matches baselines at twice the model size on zero-shot evaluation (Section 4.2, Table 1).

## Limits

- The language-model comparisons are at the paper's sizes: scaling laws from about 125M to about 1.3B parameters trained on the Pile, and a 2.8B-parameter model trained for up to 300B tokens (Sections 4.2 and E.2).
- The paper states no theorem that selective SSMs are more expressive than time-invariant ones; it motivates selection by the selective copying and induction-head tasks and by the gating connection of Theorem 1 (Sections 3.1 and 3.5).
- The hardware-aware algorithm is benchmarked on A100 GPUs against optimized Transformer kernels, not against every implementation of the same model (Sections 4.5 and E.5).