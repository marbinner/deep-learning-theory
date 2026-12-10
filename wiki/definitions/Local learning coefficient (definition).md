---
type: definition
kind: quantity
summary: The rational exponent with which the volume of the parameters within a tolerance of the population loss at a local minimum grows as the tolerance shrinks.
aliases: [LLC]
source: "[[lau2024local]]"
locator: "Definition 1"
review: draft
---

Let $\theta^\star$ be a local minimum of the population risk $R$ of the negative log likelihood loss, and let $U(\theta^\star)$ be a closed ball around $\theta^\star$ on which $R(\theta^\star)$ is the smallest value of $R$. For a tolerance $\varepsilon > 0$, let

$$V(\varepsilon) = \operatorname{Vol}\bigl\{\theta \in U(\theta^\star) : R(\theta) - R(\theta^\star) < \varepsilon\bigr\}$$

be the volume of the parameters in the ball whose loss is within the tolerance of the loss at the minimum. The **local learning coefficient** is the rational number $\kappa(\theta^\star) \ge 0$ for which there are a positive integer $\nu(\theta^\star)$, the **local multiplicity**, and a constant $\chi > 0$ such that, as $\varepsilon \to 0$,

$$V(\varepsilon) = \chi\,\varepsilon^{\kappa(\theta^\star)}(-\log \varepsilon)^{\nu(\theta^\star)-1} + o\!\left(\varepsilon^{\kappa(\theta^\star)}(-\log \varepsilon)^{\nu(\theta^\star)-1}\right).$$

When $\nu(\theta^\star) = 1$ this reads $V(\varepsilon) \propto \varepsilon^{\kappa(\theta^\star)}$: the coefficient is the exponent with which the volume of the low-loss region grows as the tolerance shrinks.

```quote
$$V(\epsilon)=c\epsilon^{{\lambda({w^{*}})}}(-\log\epsilon)^{m(w^{*})-1}+o(\epsilon^{{\lambda({w^{*}})}}(-\log\epsilon)^{m(w^{*})-1}).$$

(4)

We call ${\lambda({w^{*}})}$ the Local Learning Coefficient (LLC), and $m(w^{*})$ the local multiplicity.

[...]

Thus, the LLC ${\lambda({w^{*}})}$ is the (asymptotic) volume scaling exponent near a minimum ${w^{*}}$ in the loss landscape: increasing the error tolerance by a factor of $a$ increases the volume by a factor of $a^{{\lambda({w^{*}})}}$.
```

> [!notation]
> - $U(\theta^\star)$ — a closed ball around the local minimum $\theta^\star$ on which the population risk is smallest at $\theta^\star$.
> - $\operatorname{Vol}$ — the volume of a set of parameters.
> - $V(\varepsilon)$ — the volume of the parameters in $U(\theta^\star)$ whose population risk is within $\varepsilon$ of its value at $\theta^\star$.
> - $\varepsilon$ — the tolerance on the population risk.
> - $\kappa(\theta^\star)$ — the local learning coefficient at $\theta^\star$.
> - $\nu(\theta^\star)$ — the local multiplicity at $\theta^\star$.
> - $\chi$ — a positive constant that depends on the local geometry at $\theta^\star$.

## Remarks

- The source writes the population negative log likelihood as `L(w)` and the minimum as `w^{*}`, and its `\lambda(w^{*})` and `m(w^{*})` are this note's $\kappa(\theta^\star)$ and $\nu(\theta^\star)$. It writes the tolerance as `\epsilon`, which is $\varepsilon$ here, and the constant as `c`.
- The source defines the coefficient with the Kullback–Leibler divergence in place of the population risk; the two differ by the entropy of the true distribution, which does not depend on the parameters, so the volume differences and the exponent are the same ([[lau2024local]], Appendix A and Appendix B).
- If $\theta^\star$ is a global minimum and $U(\theta^\star)$ is the whole parameter space, the coefficient is the [[Learning coefficient (definition)|learning coefficient]] of the model, truth and prior, and the local multiplicity is its multiplicity ([[lau2024local]], Section 3).
- The coefficient is a property of the loss surface near one point, not of the function class: two models with the same parameter count can have different coefficients, and a more degenerate minimum has the smaller one.
