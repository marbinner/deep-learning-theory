---
type: assumption
summary: The initial token angles are independent and identically distributed uniformly on the circle.
axis: data
source: "[[duerinckx2026kinetic]]"
locator: "Abstract and Theorem 1.3"
review: draft
---

The initial token positions of the causal self-attention dynamics are independent and identically distributed uniformly on the one-dimensional torus, so every token angle is uniform on the circle and independent of the others. The statement is an averaged retrieval accuracy over this statistical ensemble of prompts, not a claim about a fixed prompt.

```quote
For iid uniformly distributed tokens, the limiting correlation equation can be solved in closed form, yielding a rigorous explanation of the empirically observed lost-in-the-middle phenomenon: the token retrieval profile, as a function of the source position in the prompt, is $\mathsf{U}$-shaped, with primacy, recency, and a unique interior minimum under an explicit smallness condition.
```

## Remarks

The source also extends the result to near-deterministic initial data with independent perturbations around a deterministic profile, but the theorem stated here is for the iid uniform case. The tokens are not relevance-weighted documents; every token is drawn from the same uniform distribution.
