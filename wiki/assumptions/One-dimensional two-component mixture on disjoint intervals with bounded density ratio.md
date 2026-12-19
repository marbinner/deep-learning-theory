---
type: assumption
summary: A one-dimensional mixture of two equal-weight densities supported on the disjoint intervals plus and minus a compact interval, with the ratio of the two densities bounded above and below.
axis: data
source: "[[chidambaram2024what]]"
locator: "Assumption 1; setup of Sections 2.1 and 3"
review: draft
---

Let $0<\alpha_1\le\alpha_2$. The data distribution is
$$q(u)=\tfrac12\,q^{(+)}(u)+\tfrac12\,q^{(-)}(u),$$
where $q^{(+)}$ is supported on $[\alpha_1,\alpha_2]$ and $q^{(-)}$ on $[-\alpha_2,-\alpha_1]$, and there is $\rho\ge 1$ with
$$\frac1\rho\le\frac{q^{(-)}(u_1)}{q^{(+)}(u_2)}\le\rho\qquad\text{for every }u_1\in(-\alpha_2,-\alpha_1),\ u_2\in(\alpha_1,\alpha_2).$$

The source's theorems on this mixture carry one more constant, `$\beta$`, that Assumption 1 as rendered does not define: the informal Theorem 1 in the introduction says the two components are `$\beta$`-bounded and hides its dependence on $\beta$ in the conclusion, and Theorem 4 assumes `ln(w)/(16*sqrt(w)) <= (alpha_1*alpha_2)/beta` together with a lower bound on `ln(w)/ln ln(w)`, where $w$ is the guidance strength. The rendered text never says what `$\beta$`-boundedness means, so this note does not state a definition it cannot check; what is checkable is that Theorem 4 restricts the guidance strength through $\beta$.

```quote
We assume the densities $p^{(1)},p^{(-1)}$ have -bounded densities with respect to each other for some $\ratio\geq 1$. Namely $\forall x_{1}\in(-\alpha_{2},-\alpha_{1}),x_{2}\in(\alpha_{1},\alpha_{2})$:

$$\frac{1}{\ratio}\leq\frac{p^{(-1)}(x_{1})}{p^{(1)}(x_{2})}\leq\ratio.$$
```

> [!notation]
> - $u$ — the one-dimensional data variable; the source writes `$x$`.
> - $q$ — the density of $u$: the mixture $q$ and its two component densities $q^{(+)}$ and $q^{(-)}$. The source writes `$p$`, `$p^{(1)}$` and `$p^{(-1)}$`.
> - $\alpha_1$ — the inner edge of the support intervals: $[\alpha_1,\alpha_2]$ supports $q^{(+)}$ and $[-\alpha_2,-\alpha_1]$ supports $q^{(-)}$.
> - $\alpha_2$ — the outer edge of the support intervals; see $\alpha_1$.
> - $\rho$ — the bound on the ratio of the two component densities; the source writes `$\ratio$`.
> - $\beta$ — the constant of the source's `$\beta$`-boundedness for the component densities, which the rendered Assumption 1 does not define and which the conclusion of Theorem 1 and the guidance-strength restriction of Theorem 4 depend on.