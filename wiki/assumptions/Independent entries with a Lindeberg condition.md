---
type: assumption
aliases: [Lindeberg condition on the entries]
summary: The entries of each column are independent, centred with unit variance, and no entry keeps a share of the variance that does not vanish as the number of rows grows.
axis: data
source: "[[yaskov2016short]]"
locator: "Equation (2)"
implies: ["[[Independent features with unit variance]]"]
review: draft
---

The entries $X_{pk}$ of a column of the design matrix are independent, with $\mathbb{E}X_{pk} = 0$ and $\mathbb{E}X_{pk}^2 = 1$ for every row $k$ and every number of rows $p$, and they satisfy the condition

$$\frac{1}{p}\sum_{k=1}^{p} \mathbb{E}\left[ X_{pk}^2 \, \mathbf{1}\{|X_{pk}| > \varepsilon \sqrt{p}\} \right] \to 0 \qquad \text{as } p \to \infty$$

for every $\varepsilon > 0$. This is the Lindeberg condition on the entries.

> [!notation]
> - $\varepsilon$ — any positive number, the threshold above which an entry counts as large.

```quote
The standard conditions include the independence of $\{X_{pk}\}_{k=1}^{p}$ and the Lindeberg condition

$$\lim_{p\to\infty}\frac{1}{p}\sum_{k=1}^{p}{\mathbb{E}}X_{pk}^{2}I(|X_{pk}|>\varepsilon\sqrt{p})=0\hskip 10.00002pt\text{for all }\varepsilon>0$$

(2)

(see Theorem 3.10 in [3]). [...] If entries of $\mathbf{x}_{p}$ are independent, this assumption is much stronger than (2).
```

## Remarks

- The condition says that no single entry keeps a share of the variance that does not vanish as the number of rows grows: an entry may be large, but only on an event whose contribution to the average tends to zero. It is what allows the rows to be replaced by Gaussian ones without changing the limit.
- It is weaker than a bound on moments of order beyond the fourth. A moment of order $4 + \eta$ for some $\eta > 0$ implies it, and so does a sub-Gaussian tail; neither is implied by it.
- [[yaskov2016short]] replaces it by a condition on quadratic forms alone, which is weaker still and does not need the entries within a column to be independent at all.