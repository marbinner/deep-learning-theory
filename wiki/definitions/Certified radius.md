---
type: definition
kind: quantity
summary: "A radius around an input within which a certificate proves that a classifier's prediction cannot change."
review: draft
---

Let $f$ be a classifier, $x$ an input, and let a chosen certificate establish that $f$ predicts the same on every input within some distance of $x$ in a fixed norm. A **certified radius** of that certificate at $x$ is a number $r \ge 0$ such that the certificate proves $f(x') = f(x)$ for every $x'$ with $\lVert x' - x \rVert < r$. When the certificate establishes a largest such radius, that largest value is the certified radius the certificate gives at $x$. A sound certificate guarantees that every input inside the ball really receives the prediction $f(x)$, so the certified radius is a lower bound on the distance from $x$ to the nearest input on which the classifier changes its prediction.

> [!notation]
> - $r$ — the certified radius around the input $x$.

## Remarks

- The certified radius belongs to a certificate, which may be weaker than the true distance from $x$ to the decision boundary of $f$. A classifier can be robust far beyond the radius that a particular certificate proves, and a certificate can fail to certify any positive radius.
- The guarantee is about constancy of the prediction, not about its correctness: a classifier may be certifiably robust around an input on which it is wrong.
