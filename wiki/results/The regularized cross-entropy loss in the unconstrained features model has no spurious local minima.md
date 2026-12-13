---
type: result
summary: With the cross-entropy loss and free features, every local minimizer is a global simplex-ETF minimizer and every other critical point is a strict saddle.
rigor: proved
kind: theorem
provenance: published
source: "[[zhu2021geometric]]"
locator: "Theorem 3.2"
assumes: ["[[Unconstrained last-layer features]]", "[[Balanced class sizes]]", "[[Feature dimension at least the number of classes]]", "[[Weight decay on the classifier, the features and the bias]]"]
independent-of: [target, initialization, algorithm, regime]
uses: ["[[Every global minimizer of the regularized cross-entropy loss in the unconstrained features model is a simplex ETF]]"]
models: ["[[Unconstrained features model]]"]
excludes: ["[[Spurious local minimum]]"]
review: draft
---

Consider the loss $f$ of [[Every global minimizer of the regularized cross-entropy loss in the unconstrained features model is a simplex ETF|the global-optimality result]], in the [[Unconstrained last-layer features|unconstrained features model]] with [[Balanced class sizes|balanced classes]] and weight decay on the classifier, the features and the bias. Assume the feature dimension is strictly larger than the number of classes, $m > C$. Then:

- every local minimizer of $f$ is a global minimizer of the form described in that result;
- every critical point of $f$ that is not a local minimizer is a strict saddle: the Hessian of $f$ at that point is non-degenerate and has at least one negative eigenvalue.

## Proof

The source proves it in Appendix C as Theorem 3.2, as the appendix overview and the heading "Proof of Theorem 3.2" place it; the main text's line "We defer all details of this proof to Appendix B" is the paper's own inconsistency, since Appendix B is headed "Proof of Theorem 3.1". The negative-curvature direction at a strict saddle is constructed inside the null space of the classifier matrix, which is where the condition $m > C$ enters. The proof connects the nonconvex problem to a low-rank convex counterpart and characterises all critical points through the optimality conditions of the convex problem.

## Remarks

The source's remark says that the result is expected to hold for $m = C$ as well, and that this is left open. [[When the feature dimension equals the number of classes the regularized cross-entropy loss in the unconstrained features model has no spurious local minima|A later result]] proves it. The consequence the authors draw is that many first-order and second-order methods are guaranteed to converge to a global minimizer under the model, and that stochastic gradient descent with random initialization in particular almost surely escapes strict saddles and converges to a global minimizer. The result itself is about the loss surface, not about a particular algorithm.
