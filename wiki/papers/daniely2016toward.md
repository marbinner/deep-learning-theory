---
type: paper
title: "Toward Deeper Understanding of Neural Networks: The Power of Initialization and a Dual View on Expressivity"
authors: [Amit Daniely, Roy Frostig, Yoram Singer]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NeurIPS 2016)"
arxiv: "1602.05897"
summary: Sets up a duality between computation skeletons and compositional kernels, and proves that a random initialization of a network replicated enough times has an empirical kernel close to the compositional kernel of the skeleton.
review: draft
---

## What it shows

- Defines the dual activation `\hat{\sigma}` of an activation `\sigma` as `\hat{\sigma}(\rho) = E_{(X,Y)\sim N_\rho} \sigma(X)\sigma(Y)`, the expectation of the product of the activation at two jointly Gaussian arguments with correlation `\rho` (Definition 4), and the dual kernel `\kappa_\sigma(\mathbf{x},\mathbf{y}) = \hat{\sigma}(\langle\mathbf{x},\mathbf{y}\rangle_{\mathcal{H}})` built from it.
- Defines the compositional kernel `\kappa_{\mathcal{S}}` of a computation skeleton `\mathcal{S}` with normalized activations by induction on its nodes: the kernel of an input node is the inner product of its coordinates, and the kernel of a non-input node is the dual activation of its activation at the average of the kernels of its inputs (Definition 5); the kernel with bias terms `\kappa^\beta_{\mathcal{S}}` is given in Definition 9.
- Proves that the empirical kernel `\kappa_{\mathbf{w}}` of a random initialization `\mathbf{w}` of the `(r,1)`-fold realization `N(\mathcal{S},r)` of a skeleton with normalized activations — `\E_{X\sim\mathcal{N}(0,1)} \sigma^2(X) = 1` — and `C`-bounded activations is within `\epsilon` of the compositional kernel `\kappa_{\mathcal{S}}` at every pair of inputs, with probability at least `1-\delta`, once the replication `r` satisfies `r \geq (4C^4)^{opt(\mathcal{S})+1} \log(8|\mathcal{S}|/\delta)/\epsilon^2` (Theorem 2); for ReLU activations the bound is `r \gtrsim opt^2(\mathcal{S}) \log(|\mathcal{S}|/\delta)/\epsilon^2` with `\epsilon \lesssim 1/opt(\mathcal{S})` (Theorem 3). The norm `\|\sigma\|` of Definition 6 is the `L^2` norm under the standard normal, `\|\sigma\| = \sqrt{\E_{X\sim\mathcal{N}(0,1)} \sigma^2(X)}`, not a supremum norm.
- Proves that the kernel space of the randomly initialized representation `\epsilon`-approximates the bounded-norm functions of the compositional kernel space, in both directions, under the same replication bounds with an extra `L^4R^4/\epsilon^4` factor (Theorems 4 and 5), so that the functions a network expresses by varying only its last layer are approximately the bounded-norm functions of `\mathcal{H}_{\mathcal{S}}`.
- Shows by the example of a fully connected versus a convolutional skeleton that the compositional kernel space tells what the network can express at moderate norm: for a fully connected skeleton with ReLU the space of norm bounded by `R = n^{1.001}` contains only low-degree polynomial features, while a skeleton with a convolutional layer contains symmetric functions of windows of adjacent coordinates (Example 1).

## Limits

- The approximation results cover the random initialization at a finite replication `r` that grows with the depth, the accuracy `\epsilon` and the failure probability `\delta`; they are not a limit as the width tends to infinity, and the polynomial growth of the required `r` in Theorems 4 and 5 is large, which the paper says is left to future work to improve or to show optimal.
- The analysis is confined to activations that are either `C`-bounded with bounded first and second derivatives or the ReLU; extending it to a broader family of activations is left for future work, as the paper states before Theorem 2.
- The results are stated for the case `k=1` of the output dimension and for networks without explicit weight sharing, with the remark that extending them is straightforward.