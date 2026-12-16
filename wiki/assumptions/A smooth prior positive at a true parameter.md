---
type: assumption
summary: The prior is a smooth density with compact support on the parameter space and is positive at a parameter that reproduces the truth.
axis: initialization
source: "[[aoyagi2025singular]]"
locator: "Section 4"
review: draft
---

The prior density $\varrho(\theta)$ over the parameters is a smooth function with compact support in the parameter space, and it is strictly positive at a parameter $\theta^\star$ that reproduces the true distribution.

```quote
Moreover,
assume that
the a priori probability density function
$\varphi(w)$ is a $C^{\infty}-$ function with compact support $W$,
satisfying $\varphi(w^{*})>0$.
```

> [!notation]
> - $\varrho$ — the prior density over the parameters.

## Remarks

- The source writes the parameter as `w`, its optimum as `w^{*}` and the prior as `\varphi(w)`; here the parameter is $\theta$, a true parameter is $\theta^\star$, and the prior density is $\varrho(\theta)$.
- With this condition the source states that the learning coefficient and its order at $\theta^\star$ do not depend on the particular shape of the prior (Theorem 2).
- The source says that if the prior vanishes at the optimal parameter, the model cannot reach it during training (Section 7).
