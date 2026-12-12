---
type: paper
title: "Monarch Mixer: A Simple Sub-Quadratic GEMM-Based Architecture"
authors: [Daniel Y. Fu, Simran Arora, Jessica Grogan, Isys Johnson, Sabri Eyuboglu, Armin W. Thomas, Benjamin Spector, Michael Poli, Atri Rudra, Christopher Ré]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2310.12109"
summary: "Introduces Monarch Mixer (M2), an architecture that mixes along the sequence and model dimensions with Monarch matrices, and a causal parameterization of those matrices from multivariate polynomial evaluation."
review: draft
---

## What it shows

- Defines an M2 layer as a mixing along the sequence axis followed by a mixing along the model dimension, each by order-2 Monarch matrices, with a learned filter multiplying the sequence between the two sequence-axis mixings and an optional pointwise nonlinearity in the second (Section 3.2, Eqs. (2) and (3)).
- Shows that an order-2 Monarch matrix with block size $\sqrt{T}$ costs $O(T^{3/2})$ in the sequence length $T$, and that a simple CUDA implementation of the M2 convolution reaches 41.4 percent FLOP utilization at input size 64K on an RTX 4090, against 24.0 percent for FlashAttention and 3.0 percent for the FFT (Section 2, Table 1; Section 3.3, Table 2).
- Gives sufficient conditions on the basis polynomials of a Monarch matrix under which the M2 convolution is causal, derived from viewing Monarch multiplication as multivariate polynomial evaluation and interpolation (Section 4, Theorem 3).
- Reports that M2-BERT matches BERT-base and BERT-large on GLUE with 27 and 24 percent fewer parameters, that M2-ViT-b reaches 79.5 percent top-1 accuracy on ImageNet-1k against 78.5 for ViT-b with about half its parameters, and that M2-GPT at 360M parameters reaches lower perplexity on the PILE than a Transformer of the same size (Section 5, Tables 3, 4, 7 and 8).

> [!notation]
> - $T$ — the length of the sequence that the layer mixes.

## Limits

The architecture is a proof of concept: the paper reports models up to 360M parameters and says that M2 has not been optimized for inference, unlike Transformers and state space models (Section 7). The causal parameterization rests on sufficient conditions on the basis polynomials (Theorem 3), and the quality results are empirical comparisons on three tasks rather than a theory of when M2 matches attention.
