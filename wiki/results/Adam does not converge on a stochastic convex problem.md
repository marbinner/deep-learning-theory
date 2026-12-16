---
type: result
summary: For any constant decay rates with the first below the square root of the second, there is a stochastic convex problem on which Adam does not converge to the optimal solution.
rigor: proved
kind: theorem
provenance: published
source: "[[reddi2018convergence]]"
locator: "Theorem 3"
assumes: ["[[Adam]]", "[[Convex loss in the parameters]]", "[[Non-negative starting point]]"]
independent-of: [data, target, architecture, regime]
uses: ["[[Regret of an online optimizer]]"]
about: ["[[Convergence of adaptive methods]]"]
review: draft
---

For any constant decay rates $\beta_1, \beta_2 \in [0, 1)$ with $\beta_1 < \sqrt{\beta_2}$, there is a stochastic convex optimization problem — a convex objective whose gradient is observed with noise — for which [[Adam]] does not converge to the optimal solution. The paper presents it as a similar example of non-convergence in the stochastic setting, alongside the online counterexample [[Adam does not converge on an online convex problem]]: at each step the loss is the large-slope linear function $Cx$ with a fixed probability $p = (1 + \delta)/(C + 1)$, chosen below one with the decay rates, and the small-slope function $-x$ otherwise, with $C$ a large constant depending on $\delta$, $\beta_1$ and $\beta_2$, so the problem is stochastic and convex with expected objective $\delta x$ whose optimum over $[-1, 1]$ is $-1$; if the starting point satisfies $x_1 \ge 0$, the expected suboptimality gap of Adam is always $\delta$, so Adam does not converge to the optimal solution.

```quote
Theorem 3. For any constant $\beta_{1},\beta_{2}\in[0,1)$ such that $\beta_{1}<\sqrt{\beta_{2}}$, there is a stochastic convex optimization problem for which Adam does not converge to the optimal solution.
```

> [!notation]
> - $\delta$ — the arbitrary small positive constant the construction is tuned to; it sets the slope of the expected objective and the expected suboptimality gap.

## Proof

The source proves it in its Appendix C: the gradient observed at a step is $C$ with probability $p = (1+\delta)/(C+1)$ and $-1$ otherwise, for a constant $C$ large enough as a function of $\delta, \beta_1, \beta_2$; a lemma shows the expected step is non-negative, so by induction the expected iterate stays at or above its start, and, if the starting point satisfies $x_1 \ge 0$, the expected iterate stays at or above zero; since the expected objective $\delta x$ is increasing, the expected suboptimality gap is always $\delta > 0$. The proof also assumes, as is routinely done in practice, that Adam performs no projection steps; the source notes that projections can be handled with a little bit of work.

## Remarks

- This is the stochastic companion of [[Adam does not converge on an online convex problem]]: the paper presents it as a similar example of non-convergence in the stochastic optimization setting, where the losses are independent draws from a fixed distribution.
- The condition $\beta_1 < \sqrt{\beta_2}$ is the one Kingma and Ba's analysis assumes, and the source notes it is typically satisfied in the parameter settings used in practice; the source also notes that the critical parameter is $\beta_2$, bounded away from one, and that the analysis extends to a decreasing first-moment rate.
- The result says Adam does not converge to the optimal solution: in the constructed problem the expected suboptimality gap is always $\delta > 0$, because the expected iterate never moves toward the optimum $-1$; the argument uses the added hypothesis that the starting point satisfies $x_1 \ge 0$.