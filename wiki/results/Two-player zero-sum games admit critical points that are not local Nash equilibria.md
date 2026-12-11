---
type: result
summary: In a two-player zero-sum game, gradient dynamics can be attracted to critical points that are not local Nash equilibria, when one player's Hessian block is indefinite.
rigor: proved
kind: theorem
provenance: published
source: "[[mazumdar2019finding]]"
locator: "Example 4 and the discussion after it"
assumes: ["[[Two-player zero-sum game]]"]
about: ["[[Min-max optimization]]"]
independent-of: [data, target, initialization, regime]
review: draft
---

Let $F$ be the value of a [[Two-player zero-sum game|two-player zero-sum game]], and let the gradient dynamics run on the pair of strategies, descending in the minimizing player's variables and ascending in the maximizing player's. At a critical point at which one of the two players' Hessian blocks is indefinite, the dynamics' Jacobian can have all its eigenvalues with strictly positive real part — the source's Example 4 gives such a point — so such a point can be a locally asymptotically stable equilibrium of the dynamics without being a local Nash equilibrium, and at such a point at least one of the two players has a direction in which they would move alone to decrease their cost. The source gives such a point in two dimensions, and notes that every saddle point of $F$ that is not a local Nash equilibrium is a candidate attractor of the dynamics, and that local minima or maxima of $F$ could also be.

> [!notation]
> - $M$ — the Jacobian of the gradient dynamics at the critical point of the example, a two-by-two matrix.
> - $a_{1}$, $a_{2}$, $c_{1}$ — the entries of $M$: the source's matrix has $a_{1}$ and $-a_{2}$ on the diagonal and $\pm c_{1}$ off it, with $a_{1}, a_{2} > 0$. The source writes them `$a$`, `$b$` and `$c$`.
> - $\omega$ — the gradient field of the value: the vector the gradient dynamics descend.
> - $S_{\mathrm{sym}}$, $A_{\mathrm{sym}}$ — the two parts of the source's decomposition of the Jacobian of the dynamics at a critical point: a symmetric matrix and an antisymmetric matrix whose sum is that Jacobian. The source writes them `$S(z)$` and `$A(z)$`, as functions of the strategy pair.

```quote
#### Example 4 .

Consider a matrix $M\in\mathbb{R}^{2\times 2}$ having the form:

$\displaystyle M=\begin{bmatrix}a&c\\
-c&-b\end{bmatrix},$

where $a,b\in\mathbb{R}$ and $a,b>0$. These conditions imply that $M$ cannot be the Jacobian of $\omega$ at an local Nash equilibria. However, if $b<a$ and $c^{2}>ab$, both of the eigenvalues of $M$ will have strictly positive real parts, and such a point could still be a LASE of the gradient dynamics.
```

## Proof

In the source, the paragraph after Example 4. The source writes the Jacobian as the sum of a symmetric matrix and an antisymmetric matrix. At a critical point that is not a local Nash equilibrium, the symmetric part must have both positive and negative eigenvalues, while the sum of the two parts has eigenvalues with strictly positive real part, so the antisymmetric part can be seen as stabilizing such points. In the source's example, both eigenvalues of $M$ have strictly positive real part when $a_{2} < a_{1}$ and $c_{1}^{2} > a_{1} a_{2}$, and the conditions $a_{1}, a_{2} > 0$ on the diagonal mean $M$ cannot be the Jacobian of $\omega$ at a local Nash equilibrium. Such a point therefore attracts the dynamics while not being a local Nash equilibrium.

## Remarks

- The source writes the Jacobian of the dynamics as `J(z)` and the strategy pair as `z = (x, y)`; this note leaves the pair unwritten. The example is a matrix, not a value function: the source presents it as a Jacobian of the required form, and its Section 5 constructs a two-dimensional game that realises it, with four attracting equilibria of which three are local Nash equilibria and one is not.
- The statement is about the attracting equilibria of the gradient dynamics. It does not say that a run converges to a non-Nash point for a given initialization, nor how often this happens; the source's Section 5 shows both behaviours in its examples, and Section 2.1 says that the non-Nash points can be common because every saddle point of $F$ that is not a local Nash equilibrium is a candidate.
- The result is what the adjusted dynamics of [[The local symplectic surgery dynamics have the differential Nash equilibria as their only attracting equilibria]] are built to rule out: the source shows in its Appendix B that consensus optimization, the symplectic gradient adjustment and the two-timescale gradient descent of earlier work can also converge to such points.
