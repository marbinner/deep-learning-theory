---
type: paper
title: "Outrageously Large Neural Networks: The Sparsely-Gated Mixture-of-Experts Layer"
authors: [Noam Shazeer, Azalia Mirhoseini, Krzysztof Maziarz, Andy Davis, Quoc Le, Geoffrey Hinton, Jeff Dean]
year: 2017
venue: "International Conference on Learning Representations (ICLR 2017), arXiv:1701.06538"
arxiv: "1701.06538"
summary: "Introduces the sparsely-gated mixture-of-experts layer: thousands of feed-forward experts, of which a noisy top-k gating network selects a sparse combination per example, with a load-balancing loss."
review: draft
---

## What it shows

- Introduces the sparsely-gated mixture-of-experts (MoE) layer: a set of feed-forward experts with separate parameters and a trainable gating network whose output is a sparse vector; the output is the gated sum of the experts' outputs, and an expert with a zero gate value need not be computed (Section 2, Equation 1).
- Proposes noisy top-k gating: tunable Gaussian noise is added to the linear scores before the softmax, only the top $k$ scores are kept and the rest are set to $-\infty$, so the gate has exactly $k$ nonzero entries and the noise helps balance the load of the experts (Section 2.1, Equations 3-5).
- Proposes two auxiliary losses that encourage equal use of the experts, added to the training loss: the importance loss, the square of the coefficient of variation of the batchwise sums of the gate values, and the load loss, its counterpart for a smooth estimator of the number of examples each expert receives, whose smoothness — and so whose differentiability — the noise term in the gating function is there to give (Section 4 and Appendix A).
- Reports language-modeling and machine-translation experiments in which the MoE layer sits between stacked LSTM layers: on the [[One Billion Word Benchmark|1-billion-word benchmark]], two high-capacity models with 4 billion parameters in their MoE layers beat the best published result while requiring only 6% of its computation, when the number of training epochs is controlled for (Section 5.1, Table 1, Appendix C.2); in the equal-cost series of Section 5.1 the flat and hierarchical MoE layers each process exactly 4 experts per input; on a 100-billion-word corpus, perplexity improves up to 65536 experts (68 billion parameters) and the MoE layer reaches 137 billion parameters at 131072 experts, with quality degrading at the largest size (Section 5.2).
- Reports that the trained experts become highly specialized by syntax and semantics (Appendix E, Table 9), and that the gating network tends to converge to large weights on the same few experts, an imbalance the paper describes as self-reinforcing and answers with the two balancing losses (Section 4).

## Limits

- The experiments are empirical: the paper proves no convergence statement for the gating network or the balancing losses, and notes that the sparsity of top-k gating "creates some theoretically scary discontinuities in the output of gating function", which they have not observed to be a problem in practice (Section 2.1).
- The machine-translation models of Section 5.3 use the strictly-balanced batchwise gating of Appendix F, which keeps the top $m$ values per expert across the batch, in place of the noisy top-k gating of Section 2.1; only the multilingual model of Section 5.4 uses noisy top-k gating.
- The load-balance experiments of Appendix A compare six combinations of the two loss weights and report that every combination with at least one loss gives very similar model quality, while no loss is much worse (Table 6).
