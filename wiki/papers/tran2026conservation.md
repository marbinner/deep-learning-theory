---
type: paper
title: "Conservation Laws for Modern Neural Architectures"
authors: [Viet-Hoang Tran, Vinh Khanh Bui, Tan Lai Ngoc, Nam Nguyen, Tuan Dam, Tan M. Nguyen]
year: 2026
venue: "International Conference on Machine Learning (ICML 2026)"
arxiv: "2606.17816"
summary: Characterizes the functions of the weights that gradient flow keeps constant for every dataset, for GELU, SiLU and SwiGLU feed-forward blocks, multi-head attention and mixtures of experts.
review: draft
---

## What it shows

- A feed-forward block with one hidden layer and GELU or SiLU units has no such function except the constants (Theorem 4.1).
- A SwiGLU block has one invariant for each hidden unit, the difference of the squared norms of its output weights and of the weights of its linear projection. The weights inside the SiLU take part in none (Theorem 4.2).
- Multi-head attention keeps, in each head, the difference of the Gram matrices of the query and key projections and that of the value and output projections, and every law is determined by these on connected pieces of their level sets (Theorem 4.3). With rotary position encoding the first is reduced to one difference of squared norms for each pair of coordinates (Theorem 4.4).
- Mixtures of SwiGLU experts keep the laws of their experts and the sum of the gating vectors, with dense gating, with sparse gating of more than one active expert, and with sigmoid gating (Theorems 4.5 to 4.7).
- In training runs on transformers, with full-batch gradient descent and with SGD, the drift of these quantities grows in proportion to the number of steps and to the square of the learning rate (Section 6).

## Limits

The laws are those of a single block, with no residual connection between blocks and no normalization layer. A law has to hold for every dataset and every initialization; a function that stays constant for one dataset is not excluded. The proofs assume a loss whose gradients in the output span the whole output space. The experiments measure how the laws drift under a finite step and do not test the claim that there are no others.
