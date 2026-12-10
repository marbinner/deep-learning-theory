---
type: assumption
summary: The loss is convex in the prediction with a bounded third derivative, and the penalty on each coefficient is strongly convex with a bounded third derivative.
axis: objective
source: "[[hu2022universality]]"
locator: "Assumptions (A.4) and (A.5)"
review: draft
---

The training objective of the [[Random features model (definition)|random features model]] is a sum of one loss per sample and one penalty per coefficient, with the penalty applied to each coefficient separately. The loss is non-negative and convex in its first argument, its third partial derivative with respect to that argument exists, and that derivative and the loss and its first two derivatives at zero are bounded by a constant times a power of the teacher's argument, the projection of the input on the teacher direction. The penalty is strongly convex, and its third derivative exists and is bounded on the whole line. The objective then has a unique minimizer.

```quote
The loss function $\ell(x;y)\geq 0$ for all $x,y$, and it is convex with respect to its first variable $x$. The third partial derivative of $\ell(x;y)$ with respect to $x$ exists. Moreover, there exist constants $C>0$ and $K_{1}\in\mathbb{Z}^{+}$ such that [...] The regularizer $h(\cdot)$ in (1) is strongly convex with parameter $\lambda>0$. In addition, $h^{\prime\prime\prime}(x)$ exists, and it is uniformly bounded over $x\in\mathbb{R}$.
```

## Remarks

- The source's quadratic loss and logistic loss both meet the condition, and so does any target that grows no faster than a polynomial, which its Remark 1 states.
- The source needs the third derivative for the leave-one-out expansion of its proof; the ridge penalty and the quadratic loss satisfy the condition, and so does the logistic loss.
- The strong convexity of the penalty is what makes the minimizer unique, and it is the reason the condition cannot be dropped for a penalty that is only convex. The source's strong convexity parameter is written `\lambda`, which is the wiki's symbol for the penalty strength; this note does not name it.
- [[Convex loss with a strongly convex ridge penalty]] is the same kind of condition from another source, with growth bounds in place of derivative bounds; neither condition implies the other, and the two are kept apart.
