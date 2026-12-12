---
type: assumption
summary: The number of training examples and the number of random features each lie strictly between two consecutive powers of the input dimension, and one of them exceeds the other by a power of the dimension.
axis: regime
source: "[[mei2022hypercontractivity]]"
locator: "Theorem 2"
review: draft
---

Let $d$ be the input dimension, $n$ the number of training examples and $m$ the number of random features. Each of the two sizes grows as a power of the dimension that is not close to an integer: there are integers $k$ and $r$ and a constant $\gamma > 0$, however small, with

$$d^{k + \gamma} \le n \le d^{k + 1 - \gamma} , \qquad d^{r + \gamma} \le m \le d^{r + 1 - \gamma} ,$$

and the two sizes are a power of the dimension apart: $m \ge n d^{\gamma}$ or $n \ge m d^{\gamma}$. The integers $k$ and $r$ are the degrees of the polynomials that $n$ samples and $m$ features can resolve; the condition leaves out the sizes near an integer power of $d$, where a degree is only partly resolved, and the sizes near each other, where the random features model interpolates at its threshold.

> [!notation]
> - $r$ — the integer with $d^{r+\gamma} \le m \le d^{r+1-\gamma}$: the degree that the number of features resolves, beside the degree $k$ that the sample size resolves.
> - $\gamma$ — a positive constant, however small.

```quote
Assume $d^{{\mathsf{s}}+\delta_{0}}\leq n\leq d^{{\mathsf{s}}+1-\delta_{0}}$ and $d^{{\mathsf{S}}+\delta_{0}}\leq N\leq d^{{\mathsf{S}}+1-\delta_{0}}$ for fixed integers ${\mathsf{s}},{\mathsf{S}}$ and for some $\delta_{0}>0$.
[...]
Assume $N\geq nd^{\delta}$ for some $\delta>0$. Then for any regularization parameter $\lambda=O_{d}(1)$ (including $\lambda=0$ identically)
[...]
Assume $n\geq Nd^{\delta}$ for some $\delta>0$. Then, for any regularization parameter $\lambda=O_{d}(n/N)$ (including $\lambda=0$ identically)
```

## Remarks

- The source writes the number of features `N`, the two integers `s` and `S` and the two margins `\delta_0` and `\delta`; this note writes $m$ for the number of features, as [[Notation for data and models]] does, $k$ and $r$ for the integers, and one constant $\gamma$ for both margins, which loses nothing since a smaller margin is a weaker condition. The source's Assumption 3(a) repeats the separation as $n \le m^{1 - \gamma}$ or $m \le n^{1-\gamma}$.
- The first window alone is close to [[Sample size below a power of the input dimension]], which bounds the sample size of kernel ridge regression, the limit of infinitely many features.
- The condition does not imply [[Proportional asymptotics]], in which the sample size and the number of features grow in proportion to the dimension and to each other.
