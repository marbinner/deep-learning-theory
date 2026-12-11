---
type: definition
kind: quantity
summary: "The expected squared Wasserstein-2 distance between the distribution a recursively fitted model represents and the original distribution: the risk of one generation of recursive training."
source: "[[shamailov2023curse]]"
locator: "Section 4.2, Eq. (4) of the preprint"
about: "[[Model collapse]]"
review: draft
---

Let $\mathcal{D}_0$ be the original distribution and let a recursive model of generation $n$ represent the distribution $\mathcal{N}(\mu_n, \Sigma_n)$, fitted from a sample of its own. The **risk** of generation $n$ is the expected squared [[Wasserstein distance]] between the two,

$$R^{n} = \mathbb{E}\left[W_2^2\bigl(\mathcal{N}(\mu_n, \Sigma_n), \mathcal{D}_0\bigr)\right] ,$$

and for a Gaussian $\mathcal{D}_0 = \mathcal{N}(\mu, \sigma^2)$ it is $\lVert \mu_n - \mu \rVert^2 + \lVert \sigma_n - \sigma \rVert^2$ in expectation, the distance of the fitted mean and standard deviation from the truth.

```quote
To measure this we can consider the Wasserstein-2 distance between two normals:

$$R^{n+1}_{W_{2}}:=W^{2}_{2}\left(\mathcal{N}(\mu,\sigma^{2}),\mathcal{N}(\mu_{n+1},\sigma^{2}_{n+1})\right)=\|\mu_{n+1}-\mu\|^{2}+\|\sigma_{n+1}-\sigma\|^{2}$$
```

## Remarks

- The source states the risk for the one-dimensional Gaussian with unbiased estimators (their Section 4.2, Equation 4) and, in the Nature version, bounds the expected squared Wasserstein-2 distance for the multidimensional case (Theorem 3.1). The wiki's [[Wasserstein distance]] is the same quantity.
- The risk measures how far the model is from the original distribution, in the geometry in which mass is transported; it is not a test error on a downstream task. A generation whose risk diverges has forgotten the original distribution even if its samples still look plausible.
- The quantity has no axis: it is measured in a setup, not a part of one.
