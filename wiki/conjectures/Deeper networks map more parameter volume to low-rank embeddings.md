---
type: conjecture
summary: Deeper networks devote a greater proportion of their parameter space to low-rank embeddings, so training is more likely to find simpler embeddings.
status: open
provenance: published
source: "[[huh2023low]]"
locator: "Conjecture 3.1"
independent-of: [data, target, objective, algorithm, regime]
shows: ["[[Low-rank bias]]"]
models: ["[[Matrix factorization]]"]
about: ["[[Low-rank bias]]"]
review: draft
---

Deeper networks have a greater proportion of parameter space that maps the input data to lower-rank embeddings; hence, deeper models are more likely to converge to functions that learn simpler embeddings.

```quote
Conjecture 3.1 . Deeper networks have a greater proportion of parameter space that maps the input data to lower-rank embeddings; hence, deeper models are more likely to converge to functions that learn simpler embeddings.
```

## Remarks

- The conjecture is stated without conditions on the data, the target, the objective or the optimizer: it is a claim about the geometry of the parameterization. The source measures it only through the distribution of the effective rank of the Gram matrix at random initialization, which it supports empirically ([[Deep networks are biased towards low-rank embeddings of the data]], Observation 3.1 of [[huh2023low]]).
- The source is explicit about the scope of the support: "Our work and existing theoretical works on gradient descent biases are not mutually exclusive and are a likely complement. We emphasize that we do not make any claims on the simplicity of the function, but only on the simplicity – lower effective rank – of the embeddings."
- The source notes that uniform sampling under the parameter distribution is an unbiased estimator of the volume of the parameter space, but that a subspace of the parameters may be more likely under gradient descent, so the measurement at initialization is not by itself a measurement of what training explores.
- The source's Theorem 3.1, [[The effective rank of a product of random Gaussian matrices decreases with the number of factors]] in the infinite-width limit, is evidence for the conjecture in the linear case. In the opposite limit, of depth at fixed width, the normalized embedding of a linear residual network with Gaussian weights collapses to rank one almost surely: [[The representations of a deep linear residual network with Gaussian weights collapse to rank one as the depth grows]]. [[Gradient flow on a matrix factorization follows greedy low-rank learning and can miss the minimum nuclear norm solution]] gives a mechanism in the matrix-factorization case.
