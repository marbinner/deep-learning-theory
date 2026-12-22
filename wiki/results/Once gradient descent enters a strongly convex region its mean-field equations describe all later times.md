---
type: result
summary: "If a run of gradient descent on a non-convex objective is slow enough in a strongly convex region at a fixed step, it converges at a rate free of the dimension, and the limits of long time and high dimension can be exchanged."
rigor: proved
kind: theorem
provenance: published
source: "[[bosch2026frozen]]"
locator: "Theorem 8.1; Proposition 8.3; Remark 8.4"
assumes: ["[[The run enters a strongly convex region at a fixed step]]", "[[Isotropic Gaussian covariates]]", "[[Labels and initial weights independent of the data matrix]]", "[[Loss and penalty with bounded second to fourth derivatives]]", "[[Proportional growth of the sample and the input dimension]]", "[[Full-batch training]]", "[[Linear predictor]]"]
proof-uses: ["[[Gradient descent on non-convex losses follows its mean-field equations up to one over the root of the sample size]]"]
frameworks: ["[[Dynamical mean-field theory]]"]
models: ["[[Generalized linear model]]", "[[Linear regression]]"]
about: ["[[Effective dynamics of summary statistics]]"]
review: draft
---

Minimize $\sum_{i=1}^n \ell(x_i^\top w; y_i) + \sum_{j=1}^p r(w_j)$ over $w \in \mathbb{R}^p$ by gradient descent, with inputs of variance $1/p$ in each entry and $n/p$ fixed and at least one. Let the loss be strongly convex in the prediction. The penalty need not be convex. Let the learning rate $\eta$ be at most the inverse of a bound on the largest eigenvalue of the Hessian. Suppose that [[The run enters a strongly convex region at a fixed step]] $t_1$, with constant $\mu$. Then with probability tending to one:

- for all $t \ge t_1$ the norm of the gradient is at most $(1-\eta\mu)^{t-t_1}$ times its value at step $t_1$, and the weights converge to the only critical point in the region, which is a strict local minimum;
- the law of the mean-field process at step $t$ converges geometrically as $t \to \infty$;
- the average over the coordinates of a continuous function of the start and the current weight, of at most quadratic growth, has the same limit whether $t \to \infty$ is taken before or after $n, p \to \infty$.

```quote
The theorem says: if this holds, and if at step $T_{0}$ the iterates move slowly compared with $\mu\varrho$, then gradient descent stays in the ball and converges there, at a rate that does not depend on $n$.
```

> [!notation]
> - $r$ — the penalty on one weight.

## Proof

Section 8 and Appendix E of the source. The gradient at step $t_1$ is close to its mean-field value, so it is small enough that the rest of the path has a length below the radius of the region. The usual contraction for strongly convex functions gives the rate, and the uniform rate allows the exchange of the limits.

## Remarks

- **It is conditional.** Whether a run enters such a region has to be shown for each problem. Proposition 8.3 gives a sufficient condition that uses only the mean-field solution at one time.
- **The examples of the source.** These are regressions with a double-well penalty. In one case a numerical solution of the mean-field equations meets the sufficient condition. In a second this condition fails, although the runs look stable at every size and seem to enter such a region. In a third the smallest eigenvalue of the Hessian falls as the dimension grows, and the hypothesis of the theorem itself seems to fail (Remark 8.4).
- SGD with a constant learning rate and new batches at every step is not covered: it does not converge to a critical point (Remark 7.12).
- The author states that the proof is formalized in Lean 4. This wiki has not checked it.
