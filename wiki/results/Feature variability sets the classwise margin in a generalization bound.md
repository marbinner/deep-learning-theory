---
type: result
summary: For a linear scorer on class-balanced data, zero-one risk is bounded by empirical cross-entropy plus classwise feature variability over squared margins, minimized by margins proportional to feature variability to the one-third power.
rigor: proved
kind: proposition
provenance: published
source: "[[zhu2026reducing]]"
locator: "Proposition 1 and Corollary 1"
assumes: ["[[Balanced class sizes]]", "[[Linear scorer on a bounded-norm feature map]]"]
independent-of: [initialization, algorithm]
about: ["[[Margins under class imbalance]]"]
review: draft
---

Let $c$ be the number of classes and $n$ the number of training examples. For each class $k$, let $\hat\mu_k$ be the empirical mean of the features $\psi(x_i)$ over the examples of class $k$ and let $\hat s_k$ be the empirical mean squared deviation of those features from $\hat\mu_k$. For a margin vector $\gamma=(\gamma_1,\ldots,\gamma_c)>0$, the zero-one risk satisfies

$$R(f)\le\frac{1}{\log 2}\hat R^{\gamma,\mathrm{ce}}(f)+\frac{4\sqrt{2}\,\Lambda c}{\sqrt{n}}\sqrt{\sum_{k=1}^{c}\frac{\lVert\hat\mu_k\rVert_2^2+\lVert\hat s_k\rVert_2^2}{\gamma_k^2}}+O\!\left(\frac{1}{\sqrt{n}}\right),$$

where $\hat R^{\gamma,\mathrm{ce}}(f)$ is the empirical risk of the classwise margin cross-entropy loss. With the average margin fixed at $\bar c=\frac{1}{c}\sum_{k=1}^{c}\gamma_k$, the complexity term is minimized when

$$\gamma_y=\frac{\bar c c\bigl(\lVert\hat\mu_y\rVert_2^2+\lVert\hat s_y\rVert_2^2\bigr)^{1/3}}{\sum_{k=1}^{c}\bigl(\lVert\hat\mu_k\rVert_2^2+\lVert\hat s_k\rVert_2^2\bigr)^{1/3}}\qquad\text{for all }y\in[c].$$

Thus a class with larger feature variability receives a larger margin in the bound, while the bound holds under [[Balanced class sizes]].

```quote
#### Proposition 1 .

For $\bm{\gamma}>\mathbf{0}$, consider $\mathcal{F}=\{(\mathbf{x},y)\mapsto\mathbf{w}_{y}^{\top}\phi(\mathbf{x})\mid\mathbf{w}_{y}\in\mathbb{R}^{d},\|\mathbf{w}\|_{2}\leq\Lambda\}$. Let $\{\|\hat{\bm{\mu}}\|_{2}^{2}\}_{k=1}^{K}$ and $\{\|\hat{\mathbf{s}}\|_{2}^{2}\}_{k=1}^{K}$ denote the per-class squared norms of the feature means and the mean squared deviations, respectively. Then, the following bound holds for all $f\in\mathcal{F}$:

$$\mathcal{R}(f)\leq\frac{1}{\ln 2}\widehat{\mathcal{R}}_{\mathcal{D}}^{\bm{\gamma},\mathsf{ce}}(f)+\frac{4\sqrt{2}\Lambda K}{\sqrt{N}}\sqrt{\sum_{k=1}^{K}\frac{\|\hat{\bm{\mu}}_{k}\|_{2}^{2}+\|\hat{\mathbf{s}}_{k}\|_{2}^{2}}{\gamma_{k}^{2}}}+\mathcal{O}(1/\sqrt{N}).$$
[...]
#### Corollary 1 .

(Our choice of $\bm{\gamma}$) For fixed $\bar{c}$, the complexity term of the bound is minimized when

$$\gamma_{y}=\frac{\bar{c}K(\|\hat{\bm{\mu}}_{y}\|_{2}^{2}+\|\hat{\mathbf{s}}_{y}\|_{2}^{2})^{\frac{1}{3}}}{\sum_{k=1}^{K}(\|\hat{\bm{\mu}}_{k}\|_{2}^{2}+\|\hat{\mathbf{s}}_{k}\|_{2}^{2})^{\frac{1}{3}}}\quad\text{for all }y\in[K].$$
```

> [!notation]
> - $c$ — the number of classes.
> - $\hat\mu_k$ — the empirical mean of the features of class $k$.
> - $\hat s_k$ — the empirical mean squared deviation of the features of class $k$ from $\hat\mu_k$.
> - $\gamma$ — the vector of class margins.
> - $\bar c$ — the fixed average margin.

## Remarks

The source's Proposition 1 is proved by bounding the empirical margin Rademacher complexity through the per-class feature means and deviations (Lemma 2), then bounding the empirical margin loss by its cross-entropy surrogate (Lemma 3). A remark after Corollary 1 gives a per-class version of the bound whose Rademacher complexity is proportional to the square root of the class feature variability. The main theory and experiments are for class-balanced training; Appendix Discussion 4 states that the main experiments omit class-imbalanced evaluation to separate imbalanced class numbers from imbalanced feature spreads, and reports an experiment combining MR2 with logit adjustment on CIFAR-100-IB-100.
