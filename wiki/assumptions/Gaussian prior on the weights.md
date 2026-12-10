---
type: assumption
summary: Every weight is drawn independently from a centred Gaussian whose variance may differ from layer to layer, so the prior over parameters is Gaussian and its negative logarithm is a ridge penalty.
axis: initialization
source: "[[bassetti2025feature]]"
locator: "Section 2.3, Eq. (7)"
review: draft
---

The weights of layer $l$ are independent and identically distributed centred Gaussian entries,

$$W^{(l)}_{ij} \sim \mathcal{N}(0, \sigma_w^2),$$

with a variance $\sigma_w^2$ that may be chosen per layer, and the biases are zero. In the Bayesian setting this is the prior over the parameters, and its negative logarithm is the ridge penalty $\sum_{i,j} (W^{(l)}_{ij})^2 / (2\sigma_w^2)$, the squared Euclidean norm of all the entries of the layer divided by twice the variance. The source writes the variance of layer $l$ as `\lambda_\ell^{-1}`.

```quote
Here, we
assume that the weights are independent normally distributed with zero means
and variance $1/\lambda_{\ell}$ at layer $\ell$. In summary: [...] For the fully connected network (FC-DLN):

$$W^{(\ell)}_{ij}\stackrel{{\scriptstyle iid}}{{\sim}}\mathcal{N}(0,\lambda_{\ell}^{-1})$$
```

## Remarks

- The source sets the biases to zero without loss of generality (Section 2.1), and the fully connected and convolutional cases differ only in which weights carry the variance (Eqs. (7) and (8)).
- A result about the exact Bayesian posterior names this condition rather than an optimizer: the prior is what the posterior is built from, and no initialization is drawn.
- [[zavatoneveth2022representation]] use the same construction with a variance $\sigma_l^2$ per layer, and [[li2021statistical]] with a single weight-noise parameter that they write `\sigma`.