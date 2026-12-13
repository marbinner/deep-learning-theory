---
type: paper
title: "How Neural Networks Extrapolate: From Feedforward to Graph Neural Networks"
authors: [Keyulu Xu, Mozhi Zhang, Jingling Li, Simon S. Du, Ken-ichi Kawarabayashi, Stefanie Jegelka]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2021"
arxiv: "2009.11848"
summary: Proves that two-layer ReLU networks trained in the neural tangent kernel regime become linear along every ray from the origin, and that they learn a linear target when the training distribution spans every direction.
review: draft
---

## What it shows

- Defines the extrapolation error as the expected loss of a trained model on a distribution supported outside the support of the training distribution (Definition 1).
- Proves that a two-layer ReLU network trained on the squared loss in the neural tangent kernel regime becomes linear along any ray from the origin, with a rate $O(1/t)$ in the distance $t$ along the ray (Theorem 1). The linear coefficient depends on the training data and on the direction.
- Proves that the same network learns a linear target function in probability as the sample size grows, when the support of the training distribution contains a connected set that meets every ray from the origin (Theorem 2). Lemma 1 gives the finite version: $2d$ examples that contain an orthogonal basis and its negative suffice.
- Proves that a one-layer graph neural network with max-readout learns the maximum degree when the training graphs span a four-dimensional space of degree statistics (Theorem 3), and states as a corollary that sum-aggregation and sum-readout do not extrapolate the maximum degree (Corollary 1).
- Hypothesizes that a network extrapolates a task when its modules only have to learn linear functions once the task's nonlinearities are encoded in the architecture or the input representation (Hypothesis 1), and supports it with experiments on max degree, shortest paths and the $n$-body problem.
- Reports experiments on ReLU, tanh, cosine and quadratic activations: a network extrapolates a target function when the activation resembles it, and ReLU networks do not extrapolate quadratic, cosine or square-root targets (Sections 3.1 and 3.3 and Figures 1, 4 and 5).

## Limits

- The two theorems are for two-layer networks in the neural tangent kernel regime: infinitely wide, in the NTK parameterization, trained by gradient descent with infinitesimal steps. The paper states its Theorem 1 for two layers in the NTK regime and reports that experiments confirm the linear extrapolation across depths, widths, learning rates and batch sizes, with the proof technique potentially extending to deeper networks.
- Theorem 2 is asymptotic in the sample size and gives no rate.
- Hypothesis 1 is stated as a hypothesis, not proved; Theorem 3 proves one instance of it for a simplified graph task with identical node features.
