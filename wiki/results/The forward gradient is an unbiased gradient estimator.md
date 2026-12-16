---
type: result
summary: For any differentiable objective and random perturbation with independent zero-mean unit-variance entries, the expectation of the forward gradient equals the true gradient.
rigor: proved
kind: theorem
provenance: published
source: "[[baydin2022gradients]]"
locator: "Theorem 1"
assumes: ["[[Forward gradient]]"]
uses: ["[[Forward gradient]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
review: draft
---

Let $\mathcal{L}:\mathbb{R}^p\to\mathbb{R}$ be differentiable at $\theta$, and let $v$ be a perturbation vector whose entries are independent with zero mean and unit variance. Then the [[Forward gradient]] $\hat g(\theta)$ satisfies

$$\mathbb{E}_v\bigl[\hat g(\theta)\bigr] = \nabla_\theta \mathcal{L}(\theta).$$

```quote
#### Theorem 1 .

The forward gradient $\bm{g}(\bm{\theta})$ is an unbiased estimator of the gradient $\nabla f(\bm{\theta})$ .
```

## Proof

The source proves the theorem in Section 3.2. Write the directional derivative as $\sum_i \partial_i \mathcal{L}(\theta) v_i$. Expanding the $j$-th coordinate of $\hat g$ gives $\sum_i \partial_i \mathcal{L}(\theta) v_i v_j$; taking expectation over $v$ leaves $\partial_j \mathcal{L}(\theta)$ because the entries are independent with zero mean and unit variance. The wiki has not reproduced the full coordinate calculation here.
