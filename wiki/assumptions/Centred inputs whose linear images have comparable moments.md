---
type: assumption
summary: "The inputs have mean zero and a positive definite covariance, and for every linear image of the input a higher moment is at most a constant times its second moment."
axis: data
source: "[[rawal2026theory]]"
locator: "Assumption 2.1 (a) and (c), Section 2"
review: draft
---

The input has mean zero and a positive definite covariance $\Sigma$, scaled so that its largest eigenvalue is one. For a number $q \ge 2$ there is a constant $\kappa$ such that for every matrix $M$ with $d$ columns

$$\bigl( \mathbb{E} \lVert M x \rVert^{2q} \bigr)^{1/(2q)} \le \kappa \, \bigl( \mathbb{E} \lVert M x \rVert^{2} \bigr)^{1/2} .$$

```quote
every linear image of $x$ has a controlled $2q$-th moment: for every real matrix $P$ with $d$ columns, [...] It holds for Gaussian inputs and, more generally, for input laws with the corresponding uniform sub-Gaussian moment comparison;
```

> [!notation]
> - $q$ — half the order of the moment.
> - $\kappa$ — the constant of the moment bound.
> - $M$ — any matrix with $d$ columns.

## Remarks

- In the source $q$ is the order of the first nonlinear term of the activation at zero, so a network asks for the moments that its activation needs.
- A finite sample that is centred and has a positive definite empirical covariance satisfies the condition for the average over the sample, with some constant (Corollary 4.4 and its proof).
