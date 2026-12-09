---
type: result
summary: For a deep matrix factorization with identity initialization, the distance from the rank-1 minimizer that gradient flow reaches is O of the initialization scale; the source states at depth 2 intuitively a power of it.
rigor: proved
kind: theorem
provenance: published
source: "[[li2021towards]]"
locator: "Theorems 6.2 and 6.4"
assumes: ["[[Positive semidefinite symmetric matrix factorization with a convex loss]]", "[[Unique top eigenvalue of the negative gradient at the origin]]", "[[Balanced initialization of a deep matrix factorization]]", "[[Identity initialization at vanishing scale]]", "[[Jacobian of the gradient at the rank-1 minimizer is diagonalizable with negative eigenvalues]]", "[[Gradient flow (definition)]]"]
independent-of: [data, target, regime]
shows: ["[[Low-rank bias]]"]
models: ["[[Matrix factorization]]"]
review: draft
---

Consider [[matrix factorization regression]] with a symmetric positive semidefinite target and a convex loss $f$, optimized by [[gradient flow (definition)|gradient flow]] from the [[identity initialization at vanishing scale]] $\alpha I$ with depth $L \ge 3$, and suppose the negative gradient at the origin has a unique top eigenvalue. Write $P = L/2$ and let $\overline{W}(t)$ be the trajectory of deep Greedy Low-Rank Learning. Then at every fixed time $t$ the trajectory of gradient flow stays $O(\alpha^{1/(P(P+1))})$ close to $\overline{W}(t)$, and every eigenvalue beyond the first is $O(\alpha)$. If moreover the limit $\overline{W}(\infty)$ exists and is a minimizer of $f$ over the positive semidefinite matrices of rank at most $1$, and the Jacobian of the gradient at that minimizer is diagonalizable with all negative real eigenvalues on its tangent space, then the distance from the gradient flow solution to $\overline{W}(\infty)$ is $O(\alpha)$: depth makes the low-rank phase effective at a larger initialization scale. The source states, "Intuitively" and without proof at depth $2$, that the $1$-low-rankness of the depth-$2$ solution is $\Omega(\alpha^{1 - \mu_2/\mu_1})$ instead, from its second warmup example; it proves only the depth-$L$ bound.

> [!notation]
> - $P$ — half the depth, $P = L/2$; the source uses it to index the phases of deep GLRL.
> - $\overline{W}(t)$ — the trajectory of deep Greedy Low-Rank Learning, the limit of the gradient flow trajectory as the initialization goes to zero.
> - $\mu_1$ — the largest eigenvalue of the negative gradient of the loss at the origin.
> - $\mu_2$ — the second largest eigenvalue of the negative gradient of the loss at the origin.

```quote
Let $P=\frac{L}{2}$, $L\geq 3$. Suppose $\left\|\nabla f({\bm{0}})\right\|_{2}=\lambda_{1}(-\nabla f({\bm{0}}))>\max\{\lambda_{2}(-\nabla f({\bm{0}})),0\}$,22 2 $\left\|\nabla f({\bm{0}})\right\|_{2}=\lambda_{1}(-\nabla f({\bm{0}}))$ is a technical assumption which we believe could be removed with a more refined analysis. [...] Intuitively, the $1$-low-rankness of the depth-2 solution is $\Omega(\alpha^{1-\mu_{2}/\mu_{1}})$, which can be seen from the second warmup example in Section 4. For the depth-$L$ solution, though it may diverge from the trajectory of deep GLRL more than the depth-2 solution does, its $1$-low-rankness is only $O(\alpha)$, as shown in Theorem 6.4. [...] In the same settings as Theorem 6.2, if $\overline{{}{\bm{W}}}(\infty)$ exists and is a minimizer of $f(\,\cdot\,)$ in ${\mathbb{S}}^{+}_{d,\leq 1}$, under the additional regularity assumption K.1, we have
```

## Proof

In the source, Theorems 6.2 and 6.4 with their proofs in Appendices H, I and K: Theorem 6.2 compares the trajectory with deep GLRL at fixed times; Theorem 6.4 shows a basin in the manifold of rank-1 matrices around the minimizer into which the trajectory enters and from which it converges linearly.

## Remarks

- The result is for identity initialization and symmetric positive semidefinite factorizations of a convex loss; the source notes that the dynamics for general initialization are more complicated (Appendix J of [[li2021towards]]).
- The $O(\alpha)$ at depth $L \ge 3$ is Theorem 6.4 of [[li2021towards]], a proved theorem. The $\Omega(\alpha^{1-\mu_2/\mu_1})$ at depth $2$ is the source's own statement, introduced with "Intuitively" and referred to the second warmup example of its Section 4; the source does not prove it there, and this note does not present it as proved.
- The source reads the contrast as the explanation of why depth helps in matrix factorization: at depth $2$ the low-rankness of the solution is raised to a power less than $1$ per phase, depending on the eigengap, while at depth $L \ge 3$ it is only multiplied by a constant in the first phase.
- The source reports that once $L \ge 3$, increasing the depth does not improve the order of low-rankness significantly (Figure 5 of [[li2021towards]]).
