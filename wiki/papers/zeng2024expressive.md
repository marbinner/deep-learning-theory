---
type: paper
title: "The Expressive Power of Low-Rank Adaptation"
authors: [Yuchen Zeng, Kangwook Lee]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2310.17513"
review: draft
summary: Proves that low-rank adapters can exactly represent a target of the same width and at most the depth of the frozen network, bounds the error below that rank, and extends the exact result to transformers.
---

## What it shows

> [!notation]
> - $E$ — the difference between the target matrix and the product of the frozen weight matrices.
> - $D$ — the width of the networks in the paper's notation.

- For a frozen linear model that is a product of $L$ weight matrices and a one-layer linear target, the smallest operator-norm error achievable by rank-$R$ adapters on every layer is the $(RL+1)$-th largest singular value of the difference between the target matrix and the product of the frozen matrices; when $R \ge \lceil \operatorname{rank}(E)/L\rceil$ the adapted model equals the target exactly (Lemma 1).
- For fully connected ReLU networks of the same width, with the frozen network at least as deep as the target, there exist rank-$R$ adapters and updated biases that make the adapted network equal the target on a bounded input set, provided a non-singularity condition on the weight matrices holds and $R$ is at least the largest per-layer rank gap divided by the number of frozen layers used per target layer (Theorem 3). For weight matrices drawn from continuous distributions the condition holds with probability one, and a rank of the width divided by that number of layers suffices (Corollary 4).
- When the rank is below that threshold, the expected approximation error is bounded by the singular values of the per-layer differences, multiplied by the magnitudes of the target weights and the input covariance (Theorem 5), with a version for non-uniform partitions and per-layer ranks (Theorem 6).
- For transformers, rank-$R$ adapters on the attention projections, the second feedforward weight and the output layer, with $R$ at least half of each rank-based functionality gap, make the adapted transformer equal the target transformer (Theorem 7); a version for single-head attention is given in Appendix F.1.
- Shows that tuning only the final layers cannot adapt a randomly drawn network to a one-layer target, although LoRA can (Lemma 4).
- Validates the constructions on linear models and ReLU networks of dimension $D=16$: the approximation error is near zero at the predicted rank, and for the linear model the construction matches the error of adapters found by gradient updates (Section 5, Figure 1).

## Limits

The paper studies expressivity only: it asks whether low-rank adapters exist that represent the target, and explicitly excludes optimization and generalization (Section 1). The exact statements assume non-singular weight matrices, and the constructions are not claimed to be what training finds. The FNN theorems use networks of uniform width, a bounded input set and a frozen network at least as deep as the target; the transformer theorem drops skip connections and uses a specific attention formulation (Section 4.1). The approximation-error bound for transformers below the threshold is left to future work (Section 6). In the FNN experiments the constructed adapters are worse than adapters found by gradient updates at small rank (Section 5).
