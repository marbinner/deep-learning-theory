---
type: result
summary: If the model interpolates data drawn from a compact d-dimensional manifold and the model, the target and the loss are Lipschitz, the loss falls with the dataset size at least as fast as n to the minus one over d.
rigor: proved
kind: theorem
provenance: published
source: "[[bahri2024explaining]]"
locator: "Theorem 2"
assumes: ["[[Data on a smooth manifold]]"]
uses: ["[[Resolution-limited scaling]]"]
about: ["[[Neural scaling laws]]"]
review: draft
---

Assume [[Data on a smooth manifold]] and that the model interpolates the training data. Then the test loss is bounded by

$$R(n) = O\!\left(n^{-1/d}\right),$$

with a constant that depends on the Lipschitz constants of the model, the target and the loss but not on $n$. This is [[Resolution-limited scaling]] with exponent $1/d$.

## Proof

In the source. For a test point $x$, let $\hat x$ be its nearest training point. Because the model interpolates the data, $f(\hat x) = f^\star(\hat x)$. The Lipschitz property of the loss, the model and the target bounds $\ell(f(x))$ by a constant times $\left|x - \hat x\right|$, and the mean nearest-neighbour distance of $n$ points drawn from a $d$-dimensional manifold is $O(n^{-1/d})$. Taking the expectation over test points and draws of the training set gives the bound.

## Remarks

- The theorem is a bound, not an equality. The source argues that the bound is generically an estimate, so that $R(n) = \Omega(n^{-c/d})$ for some $c \ge 2$: if the model and the target are analytic and the loss is analytic in their difference, the loss near a training point is dominated by the first non-vanishing term of a Taylor expansion, of order $k \ge 2$, giving $R(n) \asymp n^{-k/d}$; the source says an accurate piecewise-linear approximation generically gives $k \ge 4$ (Section 2.2.3).
- The constant in the bound depends on the Lipschitz constants, so the bound does not by itself predict the size of the loss, only its rate.
- For $d > 1$ the exponent $1/d$ is below one, which is what makes this the resolution-limited rather than the variance-limited regime. For $d = 1$ the bound has the same rate as the variance-limited one.
