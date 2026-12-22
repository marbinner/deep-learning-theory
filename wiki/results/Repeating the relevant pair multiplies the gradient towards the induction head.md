---
type: result
summary: In a long context of distinct rare pairs, showing the pair that answers the query b times multiplies the population gradient along the induction-head direction by b, up to a relative error of order b over the number of pairs.
rigor: proved
kind: theorem
provenance: published
source: "[[musat2026invariant]]"
locator: "Theorem 3, proof in Appendix D.5"
assumes: ["[[Block-list prediction with interchangeable tokens]]", "[[Attention-only transformer with merged key-query matrices and fixed value maps]]", "[[Cross-entropy of the next token]]", "[[Many distinct rare pairs in the context]]"]
independent-of: [initialization, algorithm]
uses: ["[[Invariant manifold of inductive reasoning]]"]
architectures: ["[[Transformers]]"]
about: ["[[Induction heads]]", "[[Birth of an induction head]]", "[[In-context versus in-weights learning]]"]
review: draft
---

Take a two-layer [[Attention-only transformer with merged key-query matrices and fixed value maps|attention-only transformer]] with one head per layer on in-context pairs. The context has $N$ pairs, all of [[Many distinct rare pairs in the context|rare tokens]], and the pair that answers the query appears $r$ times among them. Let $\theta$ be weights with an induction head only. Write $\nabla_{\mathrm{ind}}\mathcal L$ for the derivative of the loss along the direction of the induction head, and $\mathbb E_r$ for the average over sequences with $r$ repeats. Then, as $N\to\infty$ with $r$ fixed,

$$\mathbb E_{r}\left[\nabla_{\mathrm{ind}}\mathcal L(\theta)\right]=r\;\mathbb E_{1}\left[\nabla_{\mathrm{ind}}\mathcal L(\theta)\right]\left(1+O\!\left(\frac rN\right)\right).$$

```quote
In the distractor-dominated regime, where the number of context blocks grows with the burstiness held fixed [...] the ICL circuit receives a population gradient proportional to burstiness:
```

> [!notation]
> - $N$ — the number of pairs in the context.
> - $r$ — the number of times the pair that answers the query appears in the context. The source writes it `b` and calls it burstiness.
> - $\nabla_{\mathrm{ind}}$ — the derivative along the unit direction, in the space of the weights, that strengthens all three parts of the induction head together.

## Proof

Appendix D.5. The gradient is a sum over the pairs of the context. Each copy of the relevant pair gives the same expected contribution and every other pair gives zero on average. The pairs interact only through the normalisation of the softmax in the second layer, which changes by a relative amount of order $r/N$.

## Remarks

- **A statement about a gradient, not about a time.** The theorem compares two data distributions at the same weights. A gradient that is $r$ times as large at every point of the path would make gradient flow $r$ times as fast along it, but the source does not prove a formation time.
- It gives a mechanism for the observation that repetition in the data helps in-context learning, for example in [[A transformer trained on bursty data with rare classes learns in context]]. That experiment has another task and architecture.
- The leading term is itself of order $r/N$, so the gradient is small when the context is long. The quadratic growth of the formation time in [[The formation time of an induction head grows as the square of the number of context pairs]] is proved in a related model.
