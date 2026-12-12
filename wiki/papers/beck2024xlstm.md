---
type: paper
title: "xLSTM: Extended Long Short-Term Memory"
authors: ["Maximilian Beck", "Korbinian Pöppel", "Markus Spanring", "Andreas Auer", "Oleksandra Prudnikova", "Michael Kopp", "Günter Klambauer", "Johannes Brandstetter", "Sepp Hochreiter"]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2405.04517"
doi: "10.52202/079017-3417"
summary: "Introduces the xLSTM family: sLSTM with exponential gating and memory mixing, and mLSTM with a matrix memory and a covariance update rule, stacked into residual xLSTM blocks."
review: draft
---

## What it shows

- **mLSTM replaces the scalar cell state by a matrix memory** (Section 2.3): a key-value pair is stored by the covariance update `C_t = C_{t-1} + v_t k_t^\top`, with a forget gate as the decay rate and an input gate as the learning rate, and a query retrieves the value through the matrix.
- **The matrix memory is normalized by the normalizer state** (Section 2.3, Eqs. (19)-(27)): a normalizer state sums the keys weighted by the input gate and all future forget gates and records the strength of the gates, the denominator of the retrieved vector is the absolute value of its dot product with the query, lower bounded by one, and the input and forget gates may be exponential.
- **mLSTM is fully parallelizable over a sequence** (Appendix A.3): without memory mixing between the units, the recurrence can be written as a matrix product over all positions for training, while the recurrent form is retained for generation.
- **sLSTM adds exponential gating and memory mixing** (Section 2.2): a scalar cell state whose input and forget gates may be exponential, a normalizer state, and hidden-hidden connections that mix the memory cells of a head.
- **xLSTM blocks stack these cells in residual backbones** (Section 2.4): an sLSTM block uses a post up-projection, an mLSTM block a pre up-projection with a causal convolution, a learnable skip connection and a component-wise output gate, and the blocks are stacked with pre-layer normalization.
- **The xLSTM language models are trained and scaled** (Sections 4.2 and 4.3): the paper compares xLSTM with Transformers, state space models and recurrent baselines on SlimPajama at 15B tokens and trains xLSTM language models on 300B tokens.

## Limits

- The language-model results are at the paper's sizes: a method comparison on 15B tokens, with models matching a GPT-3 model of 350M parameters in size, and models from 125M to 1.3B parameters trained on 300B tokens (Sections 4.2 and 4.3).
- The paper states its own limitations (Section 5): the mLSTM CUDA kernels are not optimized and are about four times slower than FlashAttention or the scan used in Mamba, the matrix memory has high computation complexity, the forget-gate initialization must be chosen carefully, and the architecture and hyperparameters, especially for larger models, were not fully optimized.
