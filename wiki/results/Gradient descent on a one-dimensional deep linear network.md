---
type: result
summary: In a one-dimensional deep linear network of depth k, gradient descent needs at least exp(Ω(k)) iterations to reach a fixed suboptimality, both from a standard random initialization and from a near-identity initialization.
rigor: proved
kind: theorem
provenance: published
source: "[[shamir2019exponential]]"
locator: "Theorems 1 and 2"
assumes: ["[[Symmetric initialization of a one-dimensional deep linear network]]", "[[Strictly increasing smooth loss]]", "[[Deep linear network (definition)]]", "[[Gradient descent (definition)]]"]
independent-of: [data, target, regime]
models: ["[[Deep linear network]]"]
about: ["[[Learning dynamics of deep linear networks]]"]
supports: ["[[Deep plain networks have exponentially low convergence rates]]"]
review: draft
---

Train a one-dimensional [[deep linear network (definition)|deep linear network]] — the objective $f(\prod_{i=1}^{k} w_i)$ in the scalar parameters $w_1, \dots, w_k$, the product that the depth-$k$ network computes — by [[Gradient descent (definition)|gradient descent]], whose step uses the full gradient of the objective, with any step size $\eta \le \exp(ck)$, under the source's conditions on the loss (Assumption 1 of the source) and either a zero-mean unit-variance random initialization (Assumption 2 of the source) or the [[Symmetric initialization of a one-dimensional deep linear network|near-identity initialization]] (Assumption 3 of the source). Then, for positive constants $c, c'$ independent of $k$, with probability at least $1 - \exp(-\Omega(k))$ in the random case, the number of iterations required to reach suboptimality less than $c'$ is at least $\exp(\Omega(k))$. In the near-identity case the statement is deterministic and holds for every step size $\eta \le c$, for some positive constant $c$ independent of the depth.

> [!notation]
> - $c, c'$ — positive constants of the theorem, independent of the depth.
> - $\varepsilon$ — the accuracy of the positive result of the source (Theorem 3 of the source): the suboptimality that the bound of Theorem 3 reaches.

```quote
The following holds for some positive constants $c,c^{\prime}$ independent of $k$: Under Assumptions 1 and 2, if gradient descent is ran with any step size $\eta\leq\exp(ck)$, then with probability at least $1-\exp(-\Omega(k))$ over the initialization, the number of iterations required to reach suboptimality less than $c^{\prime}$ is at least $\exp(\Omega(k))$.
```

## Proof

In the source, Section 5.1 for Theorem 1 and Section 5.2 for Theorem 2. The mechanism, in the source's own account: under the assumptions, the product of any $\Omega(k)$ of the initial parameters is overwhelmingly likely to be exponentially small in $k$, so the gradient, whose $j$-th component carries the factor $\prod_{i \ne j} w_i$, is exponentially small; the proof shows that the gradient stays exponentially small within a bounded distance of the initialization, so every step is exponentially small and the number of iterations must be exponentially large.

## Remarks

- The theorem is about one-dimensional layers: each $w_i$ is a scalar and the network computes a product of scalars. The source reports experiments (Section 4) which strongly suggest that the same scaling can occur with $25\times25$ matrix layers and a negative-identity target, under Xavier and small-variance near-identity initialization, but does not prove it there.
- The conditions on the loss exclude the symmetric case in which the target lies on the other side of the increasing range of the loss; the source says that case follows by reversing the roles of positive and negative values (Section 3).
- The bound is nearly tight: for the squared-error objective, under the source's Assumption 4 and with step size $\eta = k^{-c}$ for some large enough constant $c$, gradient descent reaches accuracy within $\varepsilon$ in at most $\exp(\tilde{O}(k)) \max\{1, \log(1/\varepsilon)\}$ iterations (Theorem 3 of the source); the source calls the two bounds nearly tight, and the conditions of Assumption 4 on the objective and the initialization differ from those of the two lower bounds.
- The source itself says the result does not show that gradient-based methods cannot learn deep linear networks in general: it says its results imply that circumventing them would need additional assumptions or algorithmic modifications, among them a fine-grained dependency on the variance of the random initialization (Section 1).
- The relation to [[Deep plain networks have exponentially low convergence rates]] is supportive, not a proof of it: the conjecture is about plain convolutional networks with batch normalization trained by stochastic gradient descent with momentum on image data, while this theorem is about a scalar product trained by the gradient descent the source analyses, with no normalization and no data. The conjecture states no mechanism of its own; the source proves for its scalar setting that the product of any $\Omega(k)$ of the initial parameters is exponentially small in the depth and hence that the gradient stays exponentially small. The source states for its own setting that the optimization problem can be intractable for gradient descent when the depth is large; the filing of this theorem as supportive of the conjecture is the wiki's, not a claim of either paper.