---
type: result
summary: Under the same restricted isometry condition, basis pursuit with a noise bound recovers any signal up to the noise level plus the l1 error of its best r-term approximation, divided by sqrt(r).
rigor: proved
kind: theorem
provenance: published
source: "[[candes2006stable]]"
locator: "Theorem 2"
about: ["[[Compressed sensing]]"]
assumes: ["[[Restricted isometry property of the design matrix to order 4r]]", "[[Bounded measurement noise]]", "[[Basis pursuit with a noise bound]]"]
independent-of: [target, architecture, initialization, objective]
review: draft
---

Let the design matrix $X \in \mathbb{R}^{n \times d}$ with $n<d$ (more columns than rows) satisfy the restricted isometry condition $\delta_{3r} + 3 \delta_{4r} < 2$, and let the measurements satisfy the [[Bounded measurement noise|bounded noise condition]] with noise level $\tau$. Let $\theta^\star \in \mathbb{R}^d$ be any target signal, let $\theta_r$ be the vector obtained from $\theta^\star$ by keeping its $r$ largest entries in absolute value and setting all other entries to zero, and let $\hat\theta$ be the solution of [[Basis pursuit with a noise bound]] with that noise level. Then the recovery error is at most a constant times $\tau$ plus another constant times $\lVert \theta^\star - \theta_r \rVert_1 / \sqrt r$, where both constants depend only on the restricted isometry constant of order $4r$.

```quote
Suppose that $x_{0}$ is an arbitrary vector in $\mathbb{R}^{m}$ and let $x_{0,S}$
be the truncated vector corresponding to the $S$ largest values of
$x_{0}$ (in absolute value). Under the hypothesis of Theorem
1, the solution $x^{\sharp}$ to $(P_{2})$ obeys

$$\|x^{\sharp}-x_{0}\|_{\ell_{2}}\leq C_{1,S}\cdot\epsilon+C_{2,S}\cdot\frac{\|x_{0}-x_{0,S}\|_{\ell_{1}}}{\sqrt{S}}.$$

(6)
```

## Proof

The source proves Theorem 2 in Section 2.2. The argument repeats the tube and cone argument of Theorem 1, with a cone constraint that picks up twice the $\ell_1$ norm of the tail of $\theta^\star$ beyond its $r$ largest entries; that tail gives the second term of the bound, and the first term has the same constant as in Theorem 1 ([[candes2006stable]], Section 2.2).

## Remarks

- The source writes `x_0` for an arbitrary vector in $\mathbb{R}^m$, `S` for the number of largest entries kept, `x_{0,S}` for its truncation, `\epsilon` for the noise level, and `C_{1,S}`, `C_{2,S}` for the constants. This note writes $\theta^\star$, $r$, $\theta_r$ and $\tau$, with the design matrix normalization of [[Compressed sensing (definition)|compressed sensing]].
- The theorem does not assume the target is sparse. It says that the recovery error is controlled by the best $r$-sparse approximation error in the $\ell_1$ norm; when $\theta^\star$ is $r$-sparse that term is zero and the statement reduces to the sparse case of Theorem 1.
- The hypothesis of Theorem 2 is the hypothesis of Theorem 1 on the restricted isometry constants, namely $\delta_{3r} + 3\delta_{4r} < 2$.
