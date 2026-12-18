---
type: result
summary: For a deep matrix factorization with identity initialization, the trajectory of gradient flow comes within O of the initialization scale of the rank-1 minimizer at some time; the source states at depth 2 intuitively a power of it.
rigor: proved
kind: theorem
provenance: published
source: "[[li2021towards]]"
locator: "Theorems 6.2 and 6.4"
assumes: ["[[Positive semidefinite symmetric matrix factorization with a convex loss]]", "[[Unique top eigenvalue of the negative gradient at the origin]]", "[[Balanced initialization of a deep matrix factorization]]", "[[Identity initialization at vanishing scale]]", "[[Jacobian of the gradient at the rank-1 minimizer is diagonalizable with negative eigenvalues]]", "[[Gradient flow (definition)]]"]
independent-of: [data, target, regime]
shows: ["[[Low-rank bias]]"]
models: ["[[Matrix factorization]]"]
about: ["[[Role of depth in feature learning]]"]
review: draft
---

Consider [[matrix factorization regression]] with a symmetric positive semidefinite target and a convex loss $f$, optimized by [[gradient flow (definition)|gradient flow]] from the [[identity initialization at vanishing scale]] $\alpha I$ with depth $L \ge 3$, and suppose the negative gradient at the origin has a unique top eigenvalue. Write $P = L/2$ and let $\overline{W}(t)$ be the trajectory of deep Greedy Low-Rank Learning. Then for every fixed $t \in \mathbb{R}$, at the rescaled time $\frac{\alpha^{-(1-1/P)}}{2\mu_1(P-1)} + t$ the trajectory of gradient flow stays $O(\alpha^{1/(P(P+1))})$ close to $\overline{W}(t)$, and every eigenvalue beyond the first is $O(\alpha)$ (Equations (13) and (14) of the source). If moreover the limit $\overline{W}(\infty)$ exists and is a minimizer of $f$ over the positive semidefinite matrices of rank at most $1$, and the Jacobian of the gradient at that minimizer is diagonalizable with all negative real eigenvalues on its tangent space, then at some time the trajectory is within $O(\alpha)$ of that minimizer: $\inf_t \lVert W_{\mathrm{GF}}(t) - \overline{W}(\infty) \rVert = O(\alpha)$, where $W_{\mathrm{GF}}(t)$ is the gradient flow trajectory from $\alpha I$ (Equation (15)). Depth makes the low-rank phase effective at a larger initialization scale. The source states, "Intuitively" and without proof at depth $2$, that the $1$-low-rankness of the depth-$2$ solution is $\Omega(\alpha^{1 - \mu_2/\mu_1})$ instead, from its second warmup example; it proves only the depth-$L$ bound.

> [!notation]
> - $P$ — half the depth, $P = L/2$; the source uses it to index the phases of deep GLRL.
> - $\overline{W}(t)$ — the trajectory of deep Greedy Low-Rank Learning, the limit of the gradient flow trajectory as the initialization goes to zero.
> - $W_{\mathrm{GF}}(t)$ — the trajectory of the gradient flow from the identity initialization $\alpha I$.
> - $\mu_1$ — the largest eigenvalue of the negative gradient of the loss at the origin.
> - $\mu_2$ — the second largest eigenvalue of the negative gradient of the loss at the origin.

```quote
Suppose $f(\,\cdot\,)$ admits a unique minimizer ${\bm{W}}_{0}$ in ${\mathbb{S}}^{+}_{d,1}$, and we run GF from $\alpha{\bm{I}}$ for both depth-$2$ and depth-$L$ cases. Intuitively, the $1$-low-rankness of the depth-2 solution is $\Omega(\alpha^{1-\mu_{2}/\mu_{1}})$, which can be seen from the second warmup example in Section 4. For the depth-$L$ solution, though it may diverge from the trajectory of deep GLRL more than the depth-2 solution does, its $1$-low-rankness is only $O(\alpha)$, as shown in Theorem 6.4. [...] In the same settings as Theorem 6.2, if $\overline{{}{\bm{W}}}(\infty)$ exists and is a minimizer of $f(\,\cdot\,)$ in ${\mathbb{S}}^{+}_{d,\leq 1}$, under the additional regularity assumption K.1, we have
```

## Proof

In the source, Theorems 6.2 and 6.4 with their proofs in Appendices H, I and K: Theorem 6.2 compares the trajectory with deep GLRL at the rescaled times of Equation (13); Theorem 6.4 shows a basin in the manifold of rank-1 matrices around the minimizer into which the trajectory enters, from which it converges linearly (Theorem K.4), and whose entry point is $O(\alpha)$ from the minimizer.

## Remarks

- The result is for identity initialization and symmetric positive semidefinite factorizations of a convex loss; the source notes that the dynamics for general initialization are more complicated (Appendix J of [[li2021towards]]).
- The $O(\alpha)$ at depth $L \ge 3$ is Theorem 6.4 of [[li2021towards]], a proved theorem whose statement is the infimum $\inf_t \lVert W_{\mathrm{GF}}(t) - \overline{W}(\infty) \rVert = O(\alpha)$ and whose proof rests on Assumption K.1 of its Appendix K, a regularity condition the source expects to hold generically. The $\Omega(\alpha^{1-\mu_2/\mu_1})$ at depth $2$ is the source's own statement, introduced with "Intuitively" and referred to the second warmup example of its Section 4; the source does not prove it there, and this note does not present it as proved.
- The source reads the contrast as the explanation of why depth helps: for depth-2 GLRL the low-rankness is raised to a power less than $1$ per phase depending on the eigengap, while for deep GLRL the low-rankness is multiplied by a constant in the first phase, with the source speculating the same for later phases, supported by its experiments (Figure 2).
- The source reports that once $L \ge 3$, increasing the depth does not improve the order of low-rankness significantly (Figure 5 of [[li2021towards]]).
- On [[Role of depth in feature learning]]: in a deep matrix factorization of depth $L \ge 3$ with identity initialization, a convex loss whose negative gradient at the origin has a unique top eigenvalue, and the regularity condition K.1 of the source, the trajectory of gradient flow is within $O(\alpha)$ of the rank-1 minimizer at some time, where the source states intuitively that at depth $2$ the $1$-low-rankness of the solution is the power $\Omega(\alpha^{1 - \mu_2/\mu_1})$: the source reads this weaker dependence on the initialization as rank minimization being more likely to take effect at an initialization of practical scale — one direction of what depth adds to learning, with the depth-$L$ bound proved under the source's regularity condition and the depth-$2$ comparison only intuitive.
