---
type: assumption
summary: The target input distribution is an equal mixture of the source input distribution and a distribution supported on an orthogonal subspace with a density there.
axis: data
source: "[[lee2022surgical]]"
locator: "Appendix A.2, Defining the covariate distributions"
review: draft
---

There is a distribution $P_{\mathrm{orth}}$ with a density on a $d_{\mathrm{orth}}$-dimensional linear subspace orthogonal to the subspace supporting the source distribution. The target input distribution is the equal mixture

$$P_{\mathrm{trg}} = \frac{1}{2}\left(P_{\mathrm{src}} + P_{\mathrm{orth}}\right).$$

> [!notation]
> - $P_{\mathrm{trg}}$ — the target input distribution.
> - $P_{\mathrm{src}}$ — the source input distribution.
> - $P_{\mathrm{orth}}$ — the distribution on the orthogonal subspace.
> - $d_{\mathrm{orth}}$ — the dimension of the orthogonal subspace.

```quote
Suppose we have an orthogonal distribution $P_{\mathrm{orth}}$ which has density on a $d_{\mathrm{orth}}$ dimensional subspace. Formally, this means that there exists some $S_{\mathrm{orth}}\in\mathbb{R}^{d\times d_{\mathrm{orth}}}$ with linearly independent columns, and some distribution $P^{(z)}_{\mathrm{orth}}$ with density on $\mathbb{R}^{d_{\mathrm{orth}}}$, such that $P_{\mathrm{orth}}$ has the distribution $S_{\mathrm{orth}}z$ where $z\sim P^{(z)}_{\mathrm{orth}}$.
We assume that the support of $P_{\mathrm{orth}}$ and $P_{\mathrm{src}}$ are orthogonal—that is, the columns of $S_{\mathrm{orth}}$ and the columns of $S_{\mathrm{src}}$ are all orthogonal.

The target distribution $P_{\mathrm{trg}}$ is an equal mixture of the source distribution $P_{\mathrm{src}}$ and the orthogonal distribution $P_{\mathrm{orth}}$:

$$P_{\mathrm{trg}}=\frac{1}{2}(P_{\mathrm{src}}+P_{\mathrm{orth}})$$
```
