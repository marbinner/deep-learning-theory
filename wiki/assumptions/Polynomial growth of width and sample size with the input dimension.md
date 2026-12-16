---
type: assumption
summary: The width and the sample size grow at most as fixed powers of the input dimension.
axis: regime
source: "[[dandi2023how]]"
locator: "Section 3.3, equation (25)"
review: draft
---

There are fixed exponents $\kappa_1, \kappa_2 \ge 0$ such that the width $m$ and the sample size $n$ satisfy $m = O(d^{\kappa_1})$ and $n = O(d^{\kappa_2})$ as the input dimension $d \to \infty$. The exponents need not be equal, and the sources write the width as $p$.

```quote
Assume that $p={\cal O}(d^{\kappa_{1}})$ and $n={\cal O}(d^{\kappa_{2}})$, and that the first layer $W$ only learns a subspace $U^{\star}\subseteq V^{\star}$. Then, if $\hat{\bm{a}}$ is obtained as in Eq. (13) for any value of $\lambda$,

$$\mathbb{E}\left[\left(f^{\star}(\bm{z})-\hat{f}(\bm{z};W,\hat{\bm{a}})\right)^{2}\right]\geq\lVert P_{U^{\star},>\kappa}f^{\star}\rVert^{2}_{\gamma}-o(1),$$

(25)

where $\kappa=\min(\kappa_{1},\kappa_{2})$ and $\lVert\>\cdot\>\rVert_{\gamma}$ is the norm in $\ell^{2}(\mathbb{R},\gamma)$.
[...]
While a general proof for this conjecture would require significant additional work, we can prove some particular cases. First, it is easy to check that Proposition 8 corresponds to the $\kappa=\kappa_{1}=0$ case of the above conjecture. Second, in the next section, we prove the fairly delicate $\kappa_{1}=\kappa_{2}$ case.
```

> [!notation]
> - $\kappa_1$ — the exponent of the dimension in the bound on the width.
> - $\kappa_2$ — the exponent of the dimension in the bound on the sample size.

## Remarks

- The proportional regime is the case $\kappa_1 = \kappa_2 = 1$; the conjecture of [[dandi2023how]] is stated for general exponents while the proved case is proportional.
- The condition restricts only the relative sizes, not the target, initialization or training rule.
