---
type: assumption
summary: The activation is smooth and increasing, but its derivative is concentrated in a narrow bump, as in the construction of the source's counterexample.
axis: architecture
source: "[[young2026when]]"
locator: "Proposition 2"
models: ["[[Single-index models]]"]
review: draft
---

The activation $\varphi$ of the target is smooth and strictly increasing, with $\varphi' > 0$ pointwise, but its derivative is concentrated in a narrow bump: away from the bump $\varphi'$ is small, and the bump sits where the bulk of the projection of the input crosses at intermediate correlations. The source's construction takes $\varphi(t) = 0.005\,t + \Phi\bigl(\tfrac{t-1.25}{0.05}\bigr)$, with $\Phi$ the standard normal distribution function: a small linear part, whose slope keeps $\varphi' > 0$ and $c_1^\star > 0$, and a bump of height one and width $0.05$ at $t = 1.25$.

```quote
Let $x$ be Rademacher, $w^{*}=e_{1}$, and $\sigma(t)=0.005\,t+\Phi\bigl(\tfrac{t-1.25}{0.05}\bigr)$. Then $\sigma$ satisfies Assumption 2 with $\sigma^{\prime}>0$ and $c_{1}^{*}=0.005>0$.
```

> [!notation]
> - $v$ — the projection of the input on the target direction, $v = v_\star^\top x$.
> - $\Phi$ — the standard normal distribution function.
> - $c_1^\star$ — the generalized first Hermite coefficient of the link, $\mathbb{E}[v\,\varphi(v)]$.

## Remarks

- A convex activation cannot have a bump-concentrated derivative: the source's Appendix G shows that every nondecreasing convex activation keeps the learning signal negative on the whole band, and the source's search over random convex activations found no sign reversal.
- The source's symbol for the activation is `\sigma`; this wiki writes $\varphi$, as elsewhere.