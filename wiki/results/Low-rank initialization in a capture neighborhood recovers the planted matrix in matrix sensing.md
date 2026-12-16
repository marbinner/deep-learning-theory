---
type: result
summary: Under the capture, regularity and restricted-injectivity conditions, gradient flow from a low-rank initialization in the capture neighborhood converges to a matrix infinitesimally close to the planted one.
rigor: proved
kind: theorem
provenance: published
source: "[[eftekhari2020limitations]]"
locator: "Theorem 3.2 and Assumption 3.1"
assumes: ["[[Matrix factorization regression]]", "[[Bounded low-rank positive semidefinite target matrix]]", "[[Regular zero-training-error set of a matrix sensing instance]]", "[[Restricted injectivity of order twice the initialization rank]]", "[[Low-rank initialization in the capture neighborhood]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]", "[[No explicit regularization]]"]
independent-of: []
shows: ["[[Implicit bias]]"]
quantity: []
uses: ["[[Effective rank in matrix sensing]]"]
proof-uses: ["[[Gradient flow on a matrix factorization cannot increase the rank of its factor]]"]
models: ["[[Matrix sensing]]"]
about: ["[[Initialization and rank selection]]"]
review: draft
---

Consider [[Matrix sensing (definition)|matrix sensing]] with target $Z^\star$, measurement operator $\mathcal{A}$ and measurements $v = \mathcal{A}(Z^\star)$ satisfying [[Bounded low-rank positive semidefinite target matrix]], [[Regular zero-training-error set of a matrix sensing instance]] and [[Restricted injectivity of order twice the initialization rank]]. Minimize

$$\frac{1}{8}\lVert \mathcal{A}(UU^\top) - v \rVert^2, \qquad U \in \mathbb{R}^{D \times r},$$

by [[Gradient flow (definition)|gradient flow]] from an initialization $U_0$ satisfying [[Low-rank initialization in the capture neighborhood]]. Then gradient flow converges to a limit point $\underline U \in \mathbb{R}^{D \times r}$ such that $\underline U \underline U^\top$ is infinitesimally close to $Z^\star$, in the sense of [[Effective rank in matrix sensing]].

> [!notation]
> - $\underline U$ — the limit point of the factor under gradient flow.
> - $v$ — the vector of measurements.
> - $r$ — the factorization dimension, the number of columns of $U$.

```quote
#### Theorem 3.2 ( Implicit bias, main result ) .

Consider the framework specified by (model) and (sense).
Suppose that Assumption 3.1 is fulfilled.
Then the (flow) converges to a limit point $\underline{U}\in\mathbb{R}^{d\times p}$ such that $\underline{U}\,\underline{U}^{\top}$ is infinitesimally close to $X^{\natural}$ in (model).
```

## Proof

In [[eftekhari2020limitations]], Appendix C proves Theorem 3.2. It uses Lemma C.1 to show the rank of the factor does not increase and Lemma C.2 to show the flow stays in a neighborhood of the zero-training-error set. Łojasiewicz's theorem then shows that the flow converges to a first-order stationary point in that neighborhood, and Lemma A.4 shows that this stationary point has zero training error. The restricted injectivity condition and the rank bound identify its product with the planted matrix up to an infinitesimal error.

## Remarks

- The source writes the side length as `d`, the factorization dimension as `p`, the measurements as `b` and the target as `X^{\natural}`; this note uses $D$, $r$, $v$ and $Z^\star$.
- The objective of the source is scaled by $1/8$, which rescales time and does not change the trajectory.
- This is a capture theorem: the initialization must lie in a specific neighborhood of the zero-training-error set, and the source describes the neighborhood as difficult to estimate in practice ([[eftekhari2020limitations]], Remark 3.7). It does not state what happens for a fixed initialization outside that neighborhood.
- Together with [[Gradient flow on a matrix factorization cannot increase the rank of its factor]], the theorem bounds the rank of the recovered product by the initialization rank, while the initialization rank is required to be at least the effective rank of the target.
