---
type: result
summary: With Gaussian inputs and an orthogonally invariant initialization, the covariance of the first-layer weights after training on random labels is aligned with the input covariance.
rigor: proved
kind: proposition
provenance: published
source: "[[maennel2020what]]"
locator: "Proposition 1"
uses: ["[[Alignment of symmetric matrices]]"]
about: ["[[Memorization of random labels]]"]
review: draft
---

Consider a first layer that is either fully connected on inputs in $\mathbb{R}^d$ or convolutional with non-overlapping patches. The inputs are independent draws from $\mathcal{N}(0, \Sigma)$; in the convolutional case the patches at different positions are independent. The first-layer weights are initialized independently from a distribution invariant under the orthogonal group, and the labels are drawn independently of the inputs from a finite set. Training uses stochastic gradient descent for any number of steps. Let $w$ be a first-layer weight drawn uniformly at random after training, and let $\Sigma_w = \mathbb{E}[w w^\top]$. Then $\mathbb{E}[w] = 0$ and $\Sigma_w$ is aligned with $\Sigma$.

> [!notation]
> - $\mathcal{G}$ — the group of orthogonal transformations of $\mathbb{R}^d$ that leaves the distribution of the inputs unchanged.

## Proof

The source proves the result in Appendix C by a symmetry argument. Let $\mathcal{G}$ be the group of orthogonal transformations of $\mathbb{R}^d$ that leaves the distribution of the inputs unchanged. The distribution of the initial weights is invariant under $\mathcal{G}$, and one gradient step commutes with every orthogonal transformation in $\mathcal{G}$ because the first layer sees the inputs only through inner products and the loss is invariant under the transformations. Hence the distribution of each first-layer weight after training is invariant under $\mathcal{G}$.

A distribution with this invariance has mean zero, since $-I \in \mathcal{G}$, and its covariance has eigenspaces that contain the eigenspaces of $\Sigma$. The latter is the definition of alignment, [[Alignment of symmetric matrices]].

## Remarks

- The source writes the orthogonal group as `O(d)`.
- The proposition concerns the distribution of weights over training runs and over the units of the first layer. A single finite run only approximates this distribution.
- The source notes that the same argument applies to momentum, AdaGrad, Adam, Nesterov acceleration, weight decay and any loss that depends on the first layer through inner products, and to $\ell_2$ but not $\ell_1$ regularization of the first layer.