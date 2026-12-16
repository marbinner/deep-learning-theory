---
type: assumption
summary: "The data are iid draws of covariates and mean-zero independent noise labels from a regression function on a compact space."
axis: data
source: "[[christie2024symmetry]]"
locator: "Section 2.1"
review: draft
---

Let $\mathcal{X}$ be the closure of an open subset of $\mathbb{R}^d$, or an orientable smooth $d$-dimensional Riemannian manifold, and let $\mu$ be a probability measure on $\mathcal{X}$ with support $\mathcal{X}$; the main theorem takes $\mathcal{X}$ compact. The data are
$$y_i=f^\star(x_i)+\varepsilon_i,$$
where the covariates $x_i$ are iid draws from $\mu$ (the random-design case), the noise variables $\varepsilon_i$ are iid with mean zero and finite variance, and the noise is independent of the covariate sample $\{x_i\}$. The target $f^\star$ lies in $L^2(\mathcal{X},\mu)$.

```quote
Let $\mathcal{X}$ be the closure of any open subset of $\mathbb{R}^{d}$, or any other orientable smooth $d$-dimensional Riemannian manifold (defined in section 2.2) such as the unit sphere $S^{d}=\{x\in\mathbb{R}^{d+1}:\|x\|_{2}=1\}$. Let $\mu$ be any Borelian probability measure (with respect to the topology on $\mathcal{X}$) that has $\mathrm{supp}(\mu)=\mathcal{X}$. Suppose we collect data $\mathcal{D}=\{(X_{i},Y_{i})\}_{i=1}^{n}\subseteq\mathcal{X}\times\mathbb{R}$, with

$$Y_{i}=f(X_{i})+\epsilon_{i}$$

(2.1)

for some $f\in L^{2}(\mathcal{X},\mu)$ and independent and identically distributed (iid) mean $0$ noise variables $\epsilon_{i}$ that are independent of $\mathcal{D}_{X}=\{X_{i}\}_{i=1}^{n}$ and have finite variance. Our goal will always be to estimate $f$ from within a hypothesis class $\mathcal{F}\subseteq L^{2}(\mathcal{X},\mu)$.
```

> [!notation]
> - $\mu$ — the probability measure on the input space from which covariates are drawn.
> - $\varepsilon$ — the mean-zero label noise; $\varepsilon_i$ is the noise of the $i$-th label.

## Remarks

- The source states that its results also cover a fixed-design regime under regularity of the covariate positions (Section 2.1); this note states the random-design condition used by the theorems embedded here.
- The source writes the regression function as `f`; this note writes $f^\star$ to match the wiki's notation for the target.
