---
type: paper
title: "Transformers represent belief state geometry in their residual stream"
authors: ["Adam S. Shai", "Sarah E. Marzen", "Lucas Teixeira", "Alexander Gietelink Oldenziel", "Paul M. Riechers"]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2405.15943"
summary: "Reports that transformers trained on data from hidden Markov processes linearly encode the observer's belief over the hidden states in their residual streams, and that on one process the geometry is spread across the layers."
review: draft
---

## What it shows

- For a data-generating edge-emitting hidden Markov model (HMM), the optimal predictor updates a belief over its hidden states by the rule $\eta \mapsto \eta T^{(x)} / (\eta T^{(x)} \mathbf{1})$ after each observed token, the update of the mixed-state presentation (MSP) of the process (Section 2.2).

> [!notation]
> - $T^{(x)}$ — the token-labeled transition matrix of the HMM: its $(i,j)$ entry is the probability that, in hidden state $i$, the process emits token $x$ and moves to hidden state $j$.

- Trained on data from the Mess3 process, a four-layer, single-head transformer's final residual stream, regressed onto the belief simplex of the ground-truth process, recovers the fractal MSP geometry: a 2D subspace of the 64-dimensional residual activations matches the predicted 2-simplex (Section 3.1).
- The recovery survives controls: the simplex structure emerges gradually over training, a cross-validation that trains the regression on 20% of the input-activation pairs still recovers the geometry on the held-out 80%, and shuffling the input-point correspondences of the regression collapses its output to the centre of the simplex (Section 3.1, Figure 6).
- On the RRXOR process, whose belief states include many that are degenerate in their next-token predictions, the same regression recovers the belief geometry from the concatenation of the residual stream of all layers but not from any single layer: the correlation of the represented pairwise distances with the ground-truth belief distances is $R^2 = 0.95$, against $0.31$ with the next-token distances (Sections 3.2 and 3.3).
- Reports that the belief state is spread across the layers at each context position: the RRXOR belief geometry is represented in none of the individual layers but in their concatenation, which the paper reads as support for the hypothesis, motivated by Corollary 2 of Shalizi and Crutchfield (2001), that to perform as well as possible on next-token prediction, all the information about the past necessary to predict the entire future as well as possible must be present across the layers of each context window position's residual stream (Sections 3.3 and 4.1).
- Reports that a hand-built transformer solves RRXOR with the belief geometry not linearly represented, and reads the linear representation found by training by stochastic gradient descent as a non-trivial empirical finding (Section 4.1).

## Limits

- The processes tested are small: three to five hidden states and vocabularies of two or three tokens, and the comparison is to the belief simplex of the known ground-truth process (Sections 3 and 4.4).
- The paper does not test that the network computes a Bayesian update, and it cannot validate the framework where the ground-truth MSP cannot be computed — large minimal generating structures and long context windows (Section 4.4).