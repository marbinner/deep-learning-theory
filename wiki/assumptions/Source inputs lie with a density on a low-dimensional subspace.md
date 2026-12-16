---
type: assumption
summary: The source input distribution has a density on a linear subspace whose dimension is smaller than the input dimension.
axis: data
source: "[[lee2022surgical]]"
locator: "Appendix A.2, Defining the covariate distributions"
review: draft
---

The source input distribution $P_{\mathrm{src}}$ has a density on a $d_{\mathrm{src}}$-dimensional linear subspace of $\mathbb{R}^d$, where $d_{\mathrm{src}} < d$.

> [!notation]
> - $P_{\mathrm{src}}$ — the source input distribution.
> - $d_{\mathrm{src}}$ — the dimension of the subspace supporting the source input distribution.

```quote
Let the source distribution $P_{\mathrm{src}}$ have density on a $d_{\mathrm{src}}$-dimensional subspace, where $d_{\mathrm{src}}<d$ (recall that the input dimension is $d$). Formally, this means that there exists some $S_{\mathrm{src}}\in\mathbb{R}^{d\times d_{\mathrm{src}}}$ with linearly independent columns, and some distribution $P^{(z)}_{\mathrm{src}}$ with density on $\mathbb{R}^{d_{\mathrm{src}}}$, such that $P_{\mathrm{src}}$ has the distribution $S_{\mathrm{src}}z$ where $z\sim P^{(z)}_{\mathrm{src}}$.
```
