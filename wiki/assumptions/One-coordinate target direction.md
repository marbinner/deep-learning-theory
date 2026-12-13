---
type: assumption
summary: The direction of the target is the first coordinate direction, so the labels depend on the input through its first coordinate alone.
axis: target
source: "[[young2026when]]"
locator: "Proposition 2 and Theorem 4"
models: ["[[Single-index models]]"]
review: draft
---

The direction of the target is $v_\star = e_1$, the first coordinate direction: the labels are $y = \varphi(x_1)$, a function of the first coordinate of the input alone. This is the sparsest possible single-index target, one that a spread or $\ell_4$-incoherent condition rules out.

```quote
Let $x$ be Rademacher, $w^{*}=e_{1}$, and $\sigma(t)=0.005\,t+\Phi\bigl(\tfrac{t-1.25}{0.05}\bigr)$. Then $\sigma$ satisfies Assumption 2 with $\sigma^{\prime}>0$ and $c_{1}^{*}=0.005>0$.
```

> [!notation]
> - $v_\star$ — the direction of the target: the unit vector whose projection on the input the labels depend on. The source writes it `w^*`.
> - $e_1$ — the first coordinate direction, the target of the source's counterexample.

## Remarks

- The one-coordinate target is the sparse case the source's failure construction uses: with an activation whose derivative is concentrated in a bump, the normalized update is expelled from it, while a convex activation restores the signal (the source's Proposition 2 and Theorem 4).
- The source's Conjecture 1 asks whether sparse targets in general are learnable at the Gaussian rate under symmetric laws and convex activations; the one-coordinate target with Rademacher inputs is the case Theorem 4 settles.
- The source writes the direction `w^*` and the target `e_1`; this note writes $v_\star$ and $e_1$.