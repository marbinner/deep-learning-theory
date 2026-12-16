---
type: assumption
summary: The k-th singular value of the input-output correlation matrix is strictly larger than the next one, so the top-k singular subspace is separated from the rest.
axis: target
source: "[[martin2026silent]]"
locator: "Section 5.1.3, Theorem 10(i)"
uses: ["[[Input-output correlation matrix]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let the [[input-output correlation matrix]] $C$ of a [[deep linear network (definition)|deep linear network]] have rank $r$ and singular values $s_1 \ge s_2 \ge \cdots \ge s_r > 0$, and let $k \le \min(m,r)$ where $m$ is the hidden width of a two-layer linear network. The condition is

$$s_k > s_{k+1},$$

with $s_{r+1} := 0$. It says that the top-$k$ singular subspace of $C$ is separated from the next singular direction by a positive gap $s_k - s_{k+1}$.

```quote
Finite dimension. Assume that $\sigma_{k}>\sigma_{k+1}$ (with the convention $\sigma_{m^{*}+1}=0$). Then, almost surely

$$\limsup_{\rho\to 0}\big\|\mathbf{P}_{k,\rho}^{\mathsf{a}}(t)-\mathbf{P}_{k}^{C,\mathsf{a}}\big\|_{F}^{2}\underset{t\to\infty}{=}O\big(e^{-2(\sigma_{k}-\sigma_{k+1})t}\big).$$
```

## Remarks

- The source writes the singular values as `\sigma_i`; this wiki writes them $s_i$ because $\sigma$ is a standard deviation.
- The source states the condition inside the finite-dimensional part of Theorem 10; the same gap appears in the convergence rate of the leading singular subspace.
- The condition is on the target only. In the high-dimensional part of the same theorem the gap may vanish as the dimension grows, and then the source states only a power-law rate.
