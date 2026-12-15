---
type: result
summary: "Under the subgradient-method bound of non-smooth convex optimization, the constant schedule carries a harmonic logarithmic term in the horizon and the warmup-stable-decay schedule's bound has none: the cooldown removes the logarithmic term."
rigor: proved
kind: theorem
provenance: published
source: "[[schaipp2025agreement]]"
locator: "Theorem 3.4"
about: ["[[Choosing when to anneal]]"]
assumes: ["[[Convex Lipschitz objective]]"]
independent-of: [data, target, architecture, initialization]
quantity: ["[[Suboptimality of an iterate]]"]
models: []
architectures: []
review: draft
---

For subgradient methods on a convex $G$-Lipschitz objective, with the gradient norms bounded by a constant $G$ and the base learning rate chosen to minimise the bound of Theorem 3.1 of the source, the expected [[Suboptimality of an iterate|suboptimality]] over a horizon $T$ obeys:

- For the **constant schedule**, the bound carries, inside the square root, the harmonic number `H_{T-1}` (approximately $1 + \log T$) divided by the horizon: a logarithmic term in $T$.
- For the **[[Warmup-stable-decay|wsd]] schedule** without warmup, constant up to $T_0$ and then decaying linearly to zero, with the cooldown a fixed fraction of the horizon, the bound's square root contains no logarithmic term in $T$: the improvement of wsd over the constant schedule is essentially the absence of that term, and it happens during the cooldown period.

Here $D$ is the distance from the initial point to the point of interest, and $G$ bounds the gradient norms.

```quote
We will now compute a suboptimality bound for the wsd schedule (without warmup). We will show that if higher-order terms are ignored, the improvement of wsd over a constant schedule is essentially due to the absence of the logarithmic term $H_{T-1}$. [...] In total, the term in the square-root does not contain logarithmic terms in $T$. This is the main difference to the constant schedule (where in the square-root we have $1+H_{T-1}\approx 1+\ln(T)$).
```

> [!notation]
> - $D$ — the distance from the initial point to the point of interest.
> - $G$ — the bound on the gradient norms: $G_t = G$ for all $t$, as for a Lipschitz objective.
> - $T$ — the training horizon, in steps; $T_0$ the step at which the cooldown begins, a fixed fraction of $T$.
> - $\Lambda$ — the constants $\Lambda_1$, $\Lambda_2$, $\Lambda_3$ of the wsd bound of Theorem 3.4, none of them logarithmic in $T$.

## Proof

The source proves it in Appendix G (Theorem G.1, the full version of Theorem 3.4): plugging each schedule into the bound of Theorem 3.1 and minimising over the base learning rate gives the two bounds above; the wsd bound's harmonic difference stays bounded when the cooldown is a fixed fraction of the horizon, while the constant schedule's harmonic number grows.

## Remarks

- The bound is for subgradient methods on convex Lipschitz objectives; the match with the loss curves of language-model training is the empirical agreement the source documents (its Figure 1), not something the theorem proves.
- The schedule bounded has no warmup, and Theorem 3.4 suppresses terms that go to zero as the horizon grows; the full bound is Theorem G.1.
- The theorem says the cooldown has a role in the bound — it removes the logarithmic term — but not when to begin it: the source's simulations (its Section 4) find that with the base rate fully tuned the optimal cooldown fraction is $1$, and that for a fixed base rate the optimal fraction can be smaller than one.
- It is a theory result for subgradient methods on convex Lipschitz objectives, with no named model system or architecture; the source's experiments are on language models trained with Adam.