---
type: result
aliases: ["When the feature dimension equals the number of classes the regularized cross-entropy loss in the unconstrained features model has no spurious local minima"]
summary: With the cross-entropy loss, free features and a feature dimension equal to the number of classes, every local minimizer is a global simplex-ETF minimizer and every other critical point is a strict saddle.
rigor: proved
kind: theorem
provenance: published
source: "[[shen2024geometric]]"
locator: "Theorem 1.1, with Lemma 3.1 and the proof in Section 3"
assumes: ["[[Unconstrained last-layer features]]", "[[Balanced class sizes]]", "[[Feature dimension equal to the number of classes]]", "[[Weight decay on the classifier, the features and the bias]]"]
independent-of: [target, initialization, algorithm, regime]
uses: ["[[Every global minimizer of the regularized cross-entropy loss in the unconstrained features model is a simplex ETF]]", "[[The regularized cross-entropy loss in the unconstrained features model has no spurious local minima]]"]
implies: ["[[The strict-saddle property holds when the feature dimension equals the number of classes]]"]
models: ["[[Unconstrained features model]]"]
excludes: ["[[Spurious local minimum]]"]
review: draft
---

Consider the loss $f$ of [[Every global minimizer of the regularized cross-entropy loss in the unconstrained features model is a simplex ETF|the global-optimality result]]. It is the [[Unconstrained last-layer features|unconstrained features model]] with [[Balanced class sizes|balanced classes]], the cross-entropy loss, and weight decay on the classifier, the features and the bias. Assume the feature dimension [[Feature dimension equal to the number of classes|equals the number of classes]], $m = C$. Then:

- every local minimizer of $f$ is a global minimizer, of the form described in that result;
- every critical point of $f$ that is not a local minimizer is a strict saddle: the Hessian of $f$ at that point has at least one negative eigenvalue.

Together with [[The regularized cross-entropy loss in the unconstrained features model has no spurious local minima|the result for]] $m > C$, the landscape is benign for every feature dimension $m \ge C$.

```quote
Assume that the feature dimension $d$ is equal to the number of classes $K$. The function $f^{C}(\bm{W},\bm{H},\bm{b})$ in (1.3) is a strict saddle function with no spurious local minimum, in the sense that

1.

Any local minimizer of (1.3) is a global minimizer of (1.3).

2.

Any critical point of (1.3) that is not a local minimizer has at least one negative curvature direction, i.e., the Hessian $\nabla^{2}f^{C}(\bm{W},\bm{H},\bm{b})$, at this critical point, is non-degenerate and has at least one negative eigenvalue.
```

> [!notation]
> - $G$ — the gradient of the averaged cross-entropy term in the logits: a matrix with one row per class and one column per example.
> - $Q$ — the matrix whose columns are the features $h_{i,c}$.
> - $a$ — a unit vector in the null space of the classifier $W^{(L)}$.
> - $u$ — the left singular vector of $G$ for its largest singular value.
> - $v$ — the right singular vector of $G$ for its largest singular value.

## Proof

The source proves it in Section 3, and the step that is new is its Lemma 3.1. At a critical point, the gradients in the classifier and in the features vanish:

$$G Q^\top + \lambda_W W^{(L)} = 0, \qquad W^{(L)\top} G + \lambda_H Q = 0.$$

- Multiplying the first equation by $W^{(L)\top}$ on the left and the second by $Q^\top$ on the right gives $\lambda_W W^{(L)\top} W^{(L)} = \lambda_H Q Q^\top$.
- The two equations also give that $W^{(L)}$ and $Q$ have the same rank, at most the rank of $G$.
- The column of $G$ for an example is the vector of softmax probabilities minus the one-hot label, divided by the number of examples. Its entries sum to zero, so every column of $G$ is orthogonal to the all-ones vector and $G$ has rank at most $C - 1$.

So the rank of $W^{(L)}$ is at most $C - 1$ even when it is square. This is what the condition $m > C$ provided in [[zhu2021geometric]].

The critical points then split in two.

- **The norm of $G$ is at most $\sqrt{\lambda_W \lambda_H}$.** Then the point is a global minimizer, by Lemma C.4 of [[zhu2021geometric]], which puts no condition on the feature dimension.
- **The norm of $G$ is larger.** Take a unit vector $a$ with $W^{(L)} a = 0$. Then $\lVert Q^\top a\rVert^2 = (\lambda_W/\lambda_H)\lVert W^{(L)} a\rVert^2 = 0$. Move along the direction that changes the classifier by $(\lambda_H/\lambda_W)^{1/4}\, u a^\top$, the features by $-(\lambda_W/\lambda_H)^{1/4}\, a v^\top$ and the bias not at all. The logits do not change to first order, so the curvature of the loss term in the logits does not enter. The second derivative of $f$ along this direction is

$$-2\, u^\top G v + 2\sqrt{\lambda_W \lambda_H} = -2\left(\lVert G\rVert - \sqrt{\lambda_W\lambda_H}\right) < 0,$$

so the point is a strict saddle.

## Remarks

- The source writes the feature dimension as `d`, the number of classes as `K`, the classifier as `W` and the feature matrix as `H`. This page writes $m$, $C$, $W^{(L)}$ and $Q$, because $H$ is the Hessian in this wiki.
- The source's theorem also calls the Hessian at a strict saddle "non-degenerate". The proof shows only the negative eigenvalue, and that is all the strict-saddle property needs. This page states only that.
- The same paper proves the corresponding statement for the squared loss (its Theorem 1.2). [[zhou2022optimization]] proved that statement for $m > C$ (their Theorem 3.3), and wrote that they believe it holds for every feature dimension. Feature dimensions below $C$ remain open for both losses.
- The source is a short preprint on arXiv that names no journal or conference. Its first case rests on Lemma C.4 of [[zhu2021geometric]]. Its second case and the rank bound are the steps written out above.
