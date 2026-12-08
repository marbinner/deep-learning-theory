---
type: result
summary: With the cross-entropy loss and free features, every local minimizer is a global simplex-ETF minimizer and every other critical point is a strict saddle.
rigor: proved
kind: theorem
provenance: published
source: "[[zhu2021geometric]]"
locator: "Theorem 3.2"
assumes: ["[[Unconstrained last-layer features]]", "[[Balanced class sizes]]", "[[Feature dimension at least the number of classes]]"]
uses: ["[[Every global minimizer of the regularized cross-entropy loss in the unconstrained features model is a simplex ETF]]"]
review: draft
---

Consider the loss $f$ of [[Every global minimizer of the regularized cross-entropy loss in the unconstrained features model is a simplex ETF|the global-optimality result]], in the [[Unconstrained last-layer features|unconstrained features model]] with [[Balanced class sizes|balanced classes]] and weight decay on the classifier, the features and the bias. Assume the feature dimension is strictly larger than the number of classes, $m > C$. Then:

- every local minimizer of $f$ is a global minimizer of the form described in that result;
- every critical point of $f$ that is not a local minimizer is a strict saddle: the Hessian of $f$ at that point is non-degenerate and has at least one negative eigenvalue.

## Proof

The source proves it in Appendix C as Theorem 3.2; the paper's main text mistakenly points to Appendix B, which proves Theorem 3.1. The negative-curvature direction at a strict saddle is constructed inside the null space of the classifier matrix, which is where the condition $m > C$ enters. The proof connects the nonconvex problem to a low-rank convex counterpart and characterises all critical points through the optimality conditions of the convex problem.

## Remarks

The source's remark says that the result is expected to hold for $m = C$ as well, and that this is left open. The consequence the authors draw is that many first-order and second-order methods are guaranteed to converge to a global minimizer under the model, and that stochastic gradient descent with random initialization in particular almost surely escapes strict saddles and converges to a global minimizer. The result itself is about the loss surface, not about a particular algorithm.
