---
type: paper
title: "Phase Transitions for Feature Learning in Neural Networks"
authors: [Andrea Montanari, Zihao Wang]
year: 2026
venue: arXiv preprint
arxiv: "2602.01434"
summary: Proves that full-batch gradient descent on a two-layer network does not find the hard directions of a multi-index target in a fixed number of steps, and computes the sample ratio at which the Hessian gets a negative direction along them.
review: draft
---

## What it shows

- Studies full-batch gradient descent on the first layer of a two-layer network, on $n$ examples with Gaussian inputs in dimension $d$. The labels depend on a fixed number of directions, and $n/d$ tends to a constant (Section 1).
- Defines the hard subspace of a target: the largest set of target directions whose mean given the label and the easy directions is zero (Definition 1.1).
- Proves that after any fixed number of steps the weights are asymptotically uncorrelated with every hard direction, however many examples there are per dimension (Lemmas 2.1 and 2.2).
- Proves that the diagonal blocks of the Hessian of the training loss at such a step, one for each hidden unit, have a phase transition. With one hidden unit this is the whole Hessian. Above a sample ratio that the paper gives as a formula, a negative eigenvalue separates from the bulk and its eigenvector points partly into the hard subspace. Below it no eigenvector at the edge does (Theorems 1 and 2).
- Computes this ratio for phase retrieval with one hidden unit and compares it with simulations of gradient descent. The success rate jumps near the predicted ratio (Section 4.2).
- Shows in simulations that the test loss falls long after the training loss when the ratio is just above the threshold, which the source relates to grokking (Sections 3.2 and 4.3).

## Limits

- The theorems do not say that gradient descent learns the hard directions above the threshold. The source calls the link to the behaviour after a number of steps logarithmic in the dimension a hypothesis based on a heuristic argument, and its proof an open problem (Section 1).
- Theorem 2 describes the Hessian when time goes to infinity after the dimension, and assumes that the limiting process converges.
- For a small width above one, the blocks do not determine the smallest eigenvalue of the whole Hessian (Section 6).
- The second layer and the biases are fixed. The loss and the activation have bounded derivatives.
- The threshold belongs to gradient descent on this network. For phase retrieval with one hidden unit it is about 12 times the ratio above which some efficient algorithm does better than chance (Section 1, Figure 1).
