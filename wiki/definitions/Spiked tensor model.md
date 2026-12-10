---
type: definition
kind: object
summary: "A planted rank-one tensor observed in Gaussian noise, the tensor analogue of the spiked covariance model, whose planted vector is to be recovered."
axis: data
source: "[[montanari2014statistical]]"
models: ["[[Tensor PCA]]"]
locator: "Eq. (1), Eq. (8), Section 1"
review: draft
---

For an integer order $k \ge 2$ and a dimension $d$, the **spiked tensor model** is the observation model in which a unit vector $v^\star \in \mathbb{S}^{d-1}$ is unknown and one observes the $k$-th order tensor

$$T = \beta\, (v^\star)^{\otimes k} + Z ,$$

where $\beta \ge 0$ is the signal-to-noise ratio and $Z$ is a symmetric Gaussian noise tensor. The entries of $Z$ with distinct indices are independent normal with variance $1/(d(k-1)!)$; the tensor is built by symmetrizing a tensor $G$ of independent standard normal entries, summing over its $k!$ index permutations and multiplying by $\sqrt{k/d}/k!$. The normalization is chosen so that the noise in the projection of $T$ on a unit vector is of order $\sqrt{k/d}$. The task is to estimate $v^\star$ from $T$, and for $k$ even the vector is determined only up to a sign.

```quote
In order to investigate the fundamental tradeoffs between computational resources and statistical power in tensor PCA, we consider the simplest possible model where this arises, whereby an unknown unit vector $\mathbf{v_{0}}$ is to be inferred from noisy multilinear measurements. [...] In tensor notation, the observation model reads (see the end of this section for notations) [...] We denote by $\mathbf{G}\in\bigotimes^{k}\mathbb{R}^{n}$ a tensor with independent and identically distributed entries $\mathbf{G}_{i_{1},\cdots,i_{k}}\sim{\sf N}(0,1)$ (note that this tensor is not symmetric). We define the symmetric standard normal noise tensor $\mathbf{Z}\in\bigotimes^{k}\mathbb{R}^{n}$ by

$\displaystyle\mathbf{Z}=\frac{1}{k!}\sqrt{\frac{k}{n}}\sum_{\pi\in\mathfrak{S}_{k}}\mathbf{G}^{\pi}\,.$
```

> [!notation]
> - $T$ — the observed tensor of the spiked tensor model.
> - $v^\star$ — the planted unit vector of the spiked tensor model.
> - $\beta$ — the signal-to-noise ratio of the spiked tensor model.
> - $Z$ — the symmetric Gaussian noise tensor of the spiked tensor model.
> - $G$ — a tensor of independent standard normal entries, from which the noise tensor is built.

## Remarks

- The source writes the dimension `n`, the observed tensor `X`, the planted vector `v_0` and the noise tensor `Z`; this note writes $d$, $T$ and $v^\star$, because the wiki's $X$ is the matrix of training inputs and its $n$ is the number of training examples.
- The source calls the model the "Spiked Tensor Model" and compares it with the "spiked covariance model" of matrix PCA, in which a rank-one signal is observed in a covariance matrix rather than a tensor (Section 1). The article on the model system is [[Tensor PCA]].
- The entries with a repeated index are fixed by the symmetrization and are not independent of the others; the source states the distribution of the entries with distinct indices (Section 1.1).
- The model has no sample size: the $d^k$ entries of $T$ are the observations, and the limit that the results take is $d \to \infty$ at a fixed order $k$.
- The source states the model for an arbitrary unit vector, not for a random one: it writes that the vector is unknown and is to be inferred, and its bounds hold for every fixed $v^\star$, the probability in Theorem 2 being over the noise (Section 1 and Appendix B).
