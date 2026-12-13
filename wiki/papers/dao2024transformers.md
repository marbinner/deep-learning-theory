---
type: paper
title: "Transformers are SSMs: Generalized Models and Efficient Algorithms Through Structured State Space Duality"
authors: [Tri Dao, Albert Gu]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning"
arxiv: "2405.21060"
summary: Shows that structured state-space models are semiseparable matrices and that a scalar-identity case of them is dual to masked attention without a softmax, and builds the Mamba-2 architecture from the resulting algorithm.
review: draft
---

## What it shows

- Shows that a state-space model of state size $N$ is the same sequence transformation as multiplication by an $N$-semiseparable matrix in sequentially semiseparable form (Theorem 3.5), using that every $N$-semiseparable matrix has such a form (Proposition 3.4) and that it has $O(NT)$ parameters and a matrix-vector product in time and space $O(NT)$ (Proposition 3.6), and concludes that any state-space model of state size $N$ on a sequence of length $T$ is computed in time $O(TN)$, apart from preprocessing (Theorem 3.7).
- Defines structured masked attention, a generalization of linear attention in which the attention matrix is multiplied elementwise by any structured mask $L$, and gives it a quadratic mode and a linear mode (Definition 4.2); it gives a proof of the fact that autoregressive kernel attention with the causal mask is computed in $O(T)$ time by a recurrence (Proposition 4.1).
- Shows that 1-semiseparable structured masked attention is a special case of a diagonal state-space model whose transition matrix is a scalar multiple of the identity (Corollary 5.1), and that any structured masked attention that is an autoregressive process of bounded order has a semiseparable mask (Theorem 5.2).
- Gives an algorithm for a state-space dual model of state expansion $N$ and head dimension $P = N$ with $O(TN^2)$ training floating-point operations, $O(TN)$ inference operations and $O(N^2)$ inference memory, dominated by matrix multiplications (Theorem 6.1).
- Defines the Mamba-2 block: the decays, the input and the two projections of the state space are produced with a single projection at the beginning of the block, an extra normalization layer is added before the final output projection, and the input and output projections have one head shared across the heads of the input, the multi-value head pattern (Section 7, Proposition 7.2).
- Reports that its algorithm is 2 to 8 times faster than the optimized selective scan of Mamba at a large state expansion ($N=64$) and faster than FlashAttention-2 from a sequence length of 2K (Section 9.3, Figure 10), and that Mamba-2 matches or outperforms Mamba and a Transformer++ recipe in scaling laws from 125M to 1.3B parameters (Figure 9).
- Reports zero-shot evaluations of Mamba-2 models trained on 300B tokens of the Pile, where the 2.7B model outperforms [[Mamba-2.8B]], Pythia-2.8B and Pythia-6.9B on the average of the tasks (Table 1, whose full results are in Table 8).
- Ablates the block design, finding that the parallel projections and the extra normalization layer each help slightly (Section 9.4.1, Table 4), and the head patterns, finding that the multi-value head pattern performs best (Section 9.4.2, Table 5), and reports that a hybrid of state-space dual layers with about 10% attention layers performs better than either alone (Section 9.2.3, Table 2).

> [!notation]
> - $N$ — the state size of a state-space model: the dimension of the hidden state of one head.
> - $T$ — the length of the sequence that a sequence model acts on.
> - $P$ — the head dimension of a sequence model: the dimension of the vector that one head acts on.

## Limits

- The scalar-identity structure on the transition matrix is more restrictive than the diagonal structure of Mamba; the paper says it trades this expressivity for hardware efficiency and ease of implementation (Section 10.1).
- The language-model comparisons are at up to 2.7B parameters and 300B training tokens; the paper proves no statement about language-model quality, and its scaling laws are measurements.
- The paper says it does not know which aspect of the architecture is the main cause of the improvement on multi-query associative recall (Section 9.1).
- The kernel feature maps tried, including those of linear attention, Performer, Random Feature Attention and cosFormer, did not seem to improve over a simple pointwise activation in the ablations (Section 9.4.3).
