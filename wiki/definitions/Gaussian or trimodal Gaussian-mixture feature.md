---
type: definition
kind: object
axis: data
summary: A feature whose entries are independent, each drawn from a centred Gaussian or from a trimodal Gaussian mixture with modes at zero and plus or minus a fixed offset.
source: "[[chen2021multiple]]"
locator: "Section 3, the definition of the trimodal Gaussian mixture"
review: draft
---

A **Gaussian or trimodal Gaussian-mixture feature** is one coordinate of an input whose value is drawn independently of the other coordinates, either from the centred Gaussian distribution $\mathcal{N}(0, \sigma^2)$ or from the trimodal mixture that puts weight one third each on $\mathcal{N}(0, \sigma^2)$, $\mathcal{N}(-\mu, \sigma^2)$ and $\mathcal{N}(\mu, \sigma^2)$, with a common variance $\sigma^2$ and an offset $\mu > 0$. An input in $\mathbb{R}^D$ whose coordinates are such features has the product distribution of its coordinates; the first $d$ coordinates are the features that a model of dimension $d$ uses.

```quote
We define a family of trimodal Gaussian mixture distributions as follows

$${\mathcal{N}}^{\textnormal{mix}}_{\sigma,\mu}\triangleq{}\frac{1}{3}{\mathcal{N}}(0,\sigma^{2})+\frac{1}{3}{\mathcal{N}}(-\mu,\sigma^{2})+\frac{1}{3}{\mathcal{N}}(\mu,\sigma^{2})\,.$$
```

> [!notation]
> - $\mu$ — the offset of the two outer modes of the trimodal mixture from zero.
> - $D$ — the ambient dimension: the number of features available, of which the first $d$ are used.

## Remarks

- The paper uses the two distributions as two kinds of newly revealed feature: a standard Gaussian feature lowers the risk and a mixture feature raises it, so the choice of the mixture parameters is part of the construction of a curve and not a property that every result under this definition shares.
- The standard Gaussian is the case of a mixture with $\mu = 0$, but the paper treats the two separately because their effects on the risk have opposite signs.
