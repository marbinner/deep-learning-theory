---
type: assumption
summary: A point of the AdamW state field is an equilibrium at which the deterministic full-state dynamics is locally asymptotically stable, so states near it converge to it under the limit dynamics.
axis: trajectory
source: "[[wang2026residence]]"
locator: "Section 3.1, the small-step limit; Appendix A.1.2, the definition of local asymptotic stability"
review: draft
---

A point $e$ of the [[The AdamW state field]] is an equilibrium, where the field vanishes, and the deterministic dynamics of the full state is locally asymptotically stable at $e$: there is a neighborhood of $e$ from which every solution of the limit dynamics converges to $e$ as time goes to infinity. Stability always refers to the full-state dynamics of position, first moment and second moment together, not to the position alone.

```quote
Applying the same limits to the position update yields the
autonomous (time-independent) field below for full states
$z=(x,m,v)\in U:=\mathbb{R}^{d}\times\mathbb{R}^{d}\times(0,\infty)^{d}$ with $x\in V$:

$$f_{\lambda}(x,m,v)=\bigl(-m/(\varepsilon+\sqrt{v})-\lambda x,a(\nabla F(x)-m),b(S(x)-v)\bigr).$$

[...]

An equilibrium is a state $e\in U$ satisfying $f_{\lambda}(e)=0$.
Stability always refers to the full-state dynamics $\dot{z}=f_{\lambda}(z)$;
see Appendix A.1.2 for the precise definition.
```

> [!notation]
> - $e$ — the equilibrium: a state at which the state field of [[The AdamW state field]] vanishes.
> - $v$ — the second-moment estimate: the running average of the entrywise squared sampled gradient, as in [[Adam]].
> - $\varepsilon$ — the numerical constant in the denominator of the adaptive step, as in [[Adam]].

## Remarks

- The equilibrium of [[AdamW]] with weight decay $\lambda$ need not sit at a critical point of the loss: at a critical point of the objective the equilibrium has its position shifted away from it by the decay, and the shift depends on the sampling law through the second-moment map (Corollary 27 of the source, Appendix I).
- Local asymptotic stability of the full state is what the residence results assume; the position alone may converge while the second-moment estimate fluctuates, and Example 1 of the source is exactly a model whose position stays near equilibrium while a rare gradient sample ends full-state residence.
- The source proves (Lemma 6 of its Appendix A) that under its global conditions the continuous limit dynamics converges to a deterministic equilibrium for every sufficiently small fixed $\lambda > 0$, so the assumption is about which equilibrium the dynamics selects, not about existence.
- The condition restricts the run through the limit dynamics it follows; it is a condition on the pair of objective and optimizer, not on either alone.