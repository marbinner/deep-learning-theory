---
type: assumption
summary: Every entry of every weight matrix is drawn independently from a centred Gaussian with a variance that may differ from layer to layer, and the network has no biases.
axis: initialization
source: "[[zavatoneveth2021exact]]"
locator: "Section 2, Eq. (4)"
review: draft
---

The weights of layer $\ell$ are independent and identically distributed centred Gaussian entries of variance $\sigma_\ell^2$,

$$W^{(\ell)}_{ij} \sim \mathcal{N}(0, \sigma_\ell^2),$$

for layer-dependent variances $\sigma_\ell^2$, and the network has no bias terms. The scaling $\sigma_\ell^2 = \varsigma_\ell^2 / m_{\ell-1}$ with a width-independent $\varsigma_\ell^2$ recovers the usual scaled initializations for any choice of the $\varsigma_\ell$. This is [[Gaussian prior on the weights]] without biases.

```quote
We take the prior over the weight matrices to be an isotropic Gaussian distribution [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 18, 19, 20, 21, 22], with

$\displaystyle[W_{\ell}]_{ij}\underset{\textrm{i.i.d.}}{\sim}\mathcal{N}(0,\sigma_{\ell}^{2})$

(4)

for layer-dependent variances $\sigma_{\ell}^{2}$. [...] In particular, one usually takes $\sigma_{\ell}^{2}=\varsigma_{\ell}^{2}/n_{\ell-1}$ for some width-independent $\varsigma_{\ell}^{2}$ [2, 3, 4, 5, 6, 7, 8, 12, 24].
```

> [!notation]
> - $\varsigma_\ell$ — the width-independent scale of the weight variance of layer $\ell$, so that $\sigma_\ell^2 = \varsigma_\ell^2 / m_{\ell-1}$.

## Remarks

- The absence of biases is part of the condition because the exact-prior results of [[zavatoneveth2021exact]] rely on the rotational invariance of the Gaussian weight prior, and the source says it is unclear how best to generalize its methods to networks with non-zero bias terms; it leaves the bias case to future work.
- The condition restricts the initialization and the architecture only through the absence of biases; the widths and the depth stay free.
