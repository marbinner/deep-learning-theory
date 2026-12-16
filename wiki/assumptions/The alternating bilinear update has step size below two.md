---
type: assumption
summary: The learning rate of the alternating update on the bilinear game lies strictly between zero and two.
axis: algorithm
source: "[[gidel2019variational]]"
locator: "Appendix B.1, proof of Proposition 1"
uses: ["[[Alternating gradient descent-ascent]]"]
review: draft
---

For the alternating update of [[Alternating gradient descent-ascent]] on the unconstrained bilinear game $\min_u\max_v uv$, the learning rate satisfies $0<\eta<2$. In this range the update matrix has complex conjugate eigenvalues of modulus one, which is what makes the alternating iterates bounded but nonconvergent in the proof of Proposition 1.

```quote
By simple linear algebra, for $\eta<2$, the matrix $M\stackrel{{\scriptstyle\text{def}}}{{=}}\begin{bmatrix}1&-\eta\\
\eta&1-\eta^{2}\end{bmatrix}$ has two complex conjugate eigenvalues which are

$$\lambda_{\pm}=1-\eta\frac{\eta\pm i\sqrt{4-\eta^{2}}}{2}$$

(50)

and their squared magnitude is equal to $\det(M)=1-\eta^{2}+\eta^{2}=1$.
```

> [!notation]
> - $u$, $v$ — the minimizing and maximizing players' strategy vectors.
> - $M$ — the matrix of one alternating step.
> - $\lambda_{\pm}$ — its two complex conjugate eigenvalues.

## Remarks

- The condition is the one used in the proof of Proposition 1 of [[gidel2019variational]]; the upper bound excludes the large-step-size regime.
- The statement of Proposition 1 in the main text does not repeat the bound, so a result quoting the Proposition should name this condition explicitly.
