---
type: result
summary: For a non-negative training objective, the local minima of the objective and of the modified loss of gradient descent are the same points, and the two losses have the same zeros.
rigor: proved
kind: proposition
provenance: published
source: "[[barrett2021implicit]]"
locator: "Proposition A.10"
assumes: ["[[Gradient descent (definition)]]", "[[Non-negative training objective]]"]
uses: ["[[Backward error analysis of gradient descent]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Implicit gradient regularization]]"]
review: draft
---

Let $\mathcal{L}$ be a non-negative training objective and $\tilde{\mathcal{L}}$ the modified loss of [[Backward error analysis of gradient descent]]. Then every local minimum of $\mathcal{L}$ is a local minimum of $\tilde{\mathcal{L}}$, and the two losses have the same interpolating solutions, the locus of zeros. The modified loss therefore does not move the minima of the objective; what it changes is the path that gradient descent takes towards them, which in an overparameterized model can end at a different minimum.

```quote
Let $E$ be a non-negative loss. Then local minima of $E$ are local minima of the modified loss $\widetilde{E}$. Moreover, the two losses have the same interpolating solutions (i.e., locus of zeros).
```

## Proof

The source proves that a critical point of the objective is a critical point of the modified loss, because the gradient of the modified loss is the gradient of the objective plus a term proportional to the Hessian times the gradient, which vanishes where the gradient does. For a local minimum `theta*` of the objective it has `E(theta) >= E(theta*)` in a neighbourhood; it adds the penalty `(h/4) norm(grad E(theta))^2` on the left of this inequality, since it is non-negative, and the penalty `(h/4) norm(grad E(theta*))^2` on the right, since it is zero, so that the inequality keeps holding with the modified loss on both sides ([[barrett2021implicit]], Proposition A.10 and its proof).

## Remarks

- The proposition is about the set of minima, and not about which one the algorithm reaches: the modified flow and the original flow have the same fixed points but different trajectories between them, which is where the selection happens ([[Implicit bias of gradient descent]]).
- The source reads this as the reason IGR cannot help gradient descent escape a local minimum: within the learning rate regime where the modified equation approximates gradient descent, the iterates stay in the basin of attraction of the minima of the original loss (Remark 3.4 of the source).
- Non-negativity of the objective is what the proof of the zeros needs: a zero of a non-negative loss is a global minimum, so the gradient vanishes there and the penalty does too. The statement about local minima uses less: the penalty is non-negative and vanishes at a critical point. The source states no smoothness, analyticity or boundedness condition for this proposition.
