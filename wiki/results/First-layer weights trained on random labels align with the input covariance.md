---
type: result
summary: With Gaussian inputs and an orthogonally invariant initialization, the covariance of the first-layer weights after training on random labels is aligned with the input covariance.
rigor: proved
kind: proposition
provenance: published
source: "[[maennel2020what]]"
locator: "Proposition 1"
uses: ["[[Alignment of symmetric matrices]]"]
about: ["[[Memorization of random labels]]", "[[Benign interpolation with learned features]]"]
review: draft
---

Consider a first layer that is either fully connected on inputs in $\mathbb{R}^d$ or convolutional with non-overlapping patches. The inputs are independent draws from a centered Gaussian $\mathcal{N}(0, \Sigma)$, where $\Sigma$ is the covariance of one input; in the convolutional case one input is one patch, so $\Sigma$ is the patch covariance. The first-layer weights are initialized independently from an isotropic distribution, that is, a distribution on $\mathbb{R}^d$ invariant under the full orthogonal group $O(d)$, and the labels are drawn independently of the inputs from a finite set. Training uses stochastic gradient descent for any number of steps. Let $w$ be a first-layer weight drawn uniformly at random after training, and let $\Sigma_w = \mathbb{E}[w w^\top]$. Then $\mathbb{E}[w] = 0$ and $\Sigma_w$ is aligned with $\Sigma$.

```quote
Proposition 1. Assume the instances x are drawn i.i.d. from $\mathcal{N}(0,\Sigma_{x})$ and the initial weights in the first layer are drawn from an isotropic distribution (e.g. the standard Gaussian). Let $\textbf{w}\in\mathbb{R}^{d}$ be a random variable whose value is drawn uniformly at random from the set of weights in the first layer after training using SGD with random labels [...] Then: (1) $\mathbb{E}[\textbf{w}]=0$ and (2) $\Sigma_{w}=\mathbb{E}[\textbf{w}\cdot\textbf{w}^{T}]$ is aligned with the covariance matrix of data $\Sigma_{x}$.
```

> [!notation]
> - $\mathcal{G}$ — the group of orthogonal transformations of $\mathbb{R}^d$ that leaves the distribution of the inputs unchanged.

## Proof

The source proves the result in Appendix C by a symmetry argument. Let $\mathcal{G}$ be the group of orthogonal transformations of $\mathbb{R}^d$ that leaves the distribution of the inputs unchanged. The distribution of the initial weights is invariant under $\mathcal{G}$, and one gradient step commutes with every orthogonal transformation in $\mathcal{G}$ because the first layer sees the inputs only through inner products and the loss is invariant under the transformations. Hence the distribution of each first-layer weight after training is invariant under $\mathcal{G}$.

Let $\mathcal{G}$ be the subgroup of $O(d)$ that preserves $\Sigma$, so that $\Sigma$ is a function of the orthogonal decomposition of $\mathbb{R}^d$ into the eigenspaces of $\Sigma$. A distribution invariant under $\mathcal{G}$ has mean zero, since $-I \in \mathcal{G}$, and each eigenspace of $\Sigma$ is contained in an eigenspace of its covariance, which is the definition of alignment, [[Alignment of symmetric matrices]].

## Remarks

- On [[Benign interpolation with learned features]]: the open problem asks what condition on the data and the training rule decides whether a network that interpolates independent label noise has a learned first-layer feature aligned with the signal directions of the data, and this proposition bounds what such a criterion can be: with Gaussian inputs $\mathcal{N}(0, \Sigma)$, an orthogonally invariant initialization and labels drawn independently of the inputs, the covariance $\Sigma_w$ of the trained first-layer weights is aligned with the input covariance $\Sigma$ for any number of steps and any architecture, learning rate or schedule, by the symmetry argument of the proof, so the alignment with the principal directions of the data is produced by the training dynamics and the symmetry of the data even when the labels carry no signal — a reading of this proposition for the open problem, which the source does not draw: it leaves open the shape of the map from the eigenvalues of $\Sigma$ to those of $\Sigma_w$, and says nothing of interpolation or of a criterion on the learned feature.
- The source writes the orthogonal group as `O(d)`.
- For a finite network one can only approximate $\Sigma_w$ from several independent training runs; the source notes that the argument also applies to a single training run of an infinitely wide network, whose layers are given by weight vector distributions.
- The source notes that the same proof argument holds for any optimizer that respects the symmetries of $O(d)$ and does not use the special coordinate system of the input — it names momentum, AdaGrad, Adam, Nesterov, weight decay, etc., an open-ended list, and excludes for example Exponentiated Gradient — and for any loss that involves only the output of the network; a regularizer on the first-layer weights is allowed only if it is itself invariant under $O(d)$, which $\ell_2$ regularization is and $\ell_1$ is not, since $\ell_1$ uses the special coordinate system and the proof arguments would not hold anymore.