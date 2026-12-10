---
type: assumption
summary: "The target is smooth relative to the kernel: it equals a power of the kernel integral operator applied to a function of bounded norm."
axis: target
source: "[[bietti2021sample]]"
locator: "Section 3, assumption (A2)"
review: draft
---

Let $T_K$ be the integral operator of the kernel $K$ on $L^2$ of the input space; the source's capacity condition (A1) bounds its degrees of freedom, $\mathcal{N}_K(\lambda)\leq C_K\lambda^{-1/\alpha}$ with $\alpha>1$, and is satisfied when the eigenvalues of $T_K$ decay as $k^{-\alpha}$. The target **satisfies a source condition** when there exist $r > \frac{\alpha-1}{2\alpha}$ and $g \in L^2$ with $\lVert g \rVert_{L^2} \leq C$ such that

$$f^\star = T_K^{r} g.$$

The exponent $r$ measures the regularity of the target relative to that of the kernel: $r = 1/2$ corresponds to $f^\star$ in the reproducing kernel Hilbert space of $K$, a larger $r$ a smoother target and a smaller $r$ a rougher one.

```quote
(A1) capacity condition: ${\mathcal{N}}_{K}(\lambda)\leq C_{K}\lambda^{-1/\alpha}$ with $\alpha>1$. [...] source condition: there exists $r>\frac{\alpha-1}{2\alpha}$ and $g\in L^{2}(d\tau)$ with $\|g\|_{L^{2}(d\tau)}\leq C_{f^{*}}$ such that $f^{*}=T_{K}^{r}g$. [...] (A1) characterizes the "size" of the RKHS, and is satisfied when the eigenvalues $\lambda_{m}$ of $T_{K}$ decay as $k^{-\alpha}$.
```

> [!notation]
> - $T_K$ — the integral operator of the kernel $K$ on $L^2$ of the inputs; its eigenvalues are those of the covariance operator when the inputs are uniform.
> - $r$ — the smoothness exponent of the source condition: the target is $T_K^r$ applied to a function of bounded norm.
> - $\alpha$ — the capacity exponent: the degrees of freedom of the kernel at penalty $\lambda$ are bounded by $C_K\lambda^{-1/\alpha}$ under condition (A1) of the source, and this holds when the eigenvalues of $T_K$ decay as $k^{-\alpha}$.
> - $g$ — the function to which the source condition applies the kernel operator: $f^\star = T_K^r g$.
> - $C$ — a constant bounding the norm of $g$: $\lVert g \rVert_{L^2} \leq C$.

## Remarks

- The condition is standard in the kernel-methods literature; the source cites the bound it builds on ([[bietti2021sample]], Section 3, reference [3, Proposition 7.2]) and notes that the constraint $r > \frac{\alpha-1}{2\alpha}$ is needed for that specific bound and may be bypassed with different algorithms or analyses.
- [[Target in the unit ball of a Sobolev space]] is a source condition of a different kind: it bounds derivatives of the target on a cube rather than relating the target to one kernel.
- The exponent $r$ enters the rates of the sample-complexity statements as a power: the excess risk of the [[Kernel ridge regression (definition)|kernel ridge regression]] estimator falls as $n^{-2\alpha r/(2\alpha r+1)}$ ([[bietti2021sample]], Theorem 5).