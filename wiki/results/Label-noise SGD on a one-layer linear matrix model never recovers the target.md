---
type: result
summary: On matrix sensing with a single-layer linear model, label-noise SGD at any step size never gets closer than a fixed fraction of the initial distance to the target, so the separation of Theorem 1 uses the two-layer parameterization.
rigor: proved
kind: theorem
provenance: published
source: "[[stephanovitch2026label]]"
locator: "Proposition 13, Appendix B.6"
assumes: ["[[Matrix sensing (definition)]]", "[[Squared loss]]", "[[No explicit regularization]]", "[[Label-noise stochastic gradient descent]]", "[[Gaussian sensing matrices]]", "[[Noiseless labels]]"]
independent-of: []
excludes: ["[[Exact recovery of a signal]]"]
models: ["[[Matrix sensing]]"]
review: draft
---

Consider [[Matrix sensing (definition)|matrix sensing]] of a fixed nonzero target $M_\star \in \mathbb{R}^{d_1 \times d_2}$ of rank $r$ from $n$ noiseless Gaussian measurements with $Cr(d_1+d_2) \le n \le d_1 d_2 / 2$, and train the predicting matrix $M$ itself, with no factorization, on the [[Squared loss|squared loss]] with [[No explicit regularization|no explicit penalty]], by [[Label-noise stochastic gradient descent|label-noise SGD]] with step size $\eta$ and perturbations $\xi_k \in \{-\sigma, +\sigma\}$, where $\sigma \in (0,1)$ is the noise magnitude of the setting of Theorem 1:

$$M_{k+1}=M_{k}-\eta\nabla\ell_{i_{k},\xi_{k}}(M_{k}),\qquad\ell_{i,\xi}(M)=\frac{1}{2}\bigl(\langle A_{i},M\rangle-y_{i}-\xi\bigr)^{2},$$

where $i_k$ is drawn uniformly from $\{1, \dots, n\}$. There are numerical constants $c, C > 0$ such that, with probability at least $1 - C\mathrm{e}^{-cn}$ over the sensing matrices, for **any** step size $\eta$,

$$\left\lVert M_{k}-M_\star\right\rVert_{\mathrm{F}}\geq\frac{1}{\sqrt{8}}\left\lVert M_0-M_\star\right\rVert_{\mathrm{F}}\qquad\text{for all }k\geq 0.$$

> [!notation]
> - $M$ — the predicting matrix, trained directly with no factorization.
> - $M_\star$ — the target matrix that the measurements determine; the source writes it `M_{\star}`.
> - $M_0$ — the initial matrix of the run, at step $0$.
> - $\xi_k$ — the label perturbation drawn at step $k$, taking the values $-\sigma$ and $+\sigma$; the source writes it `\xi_{k}`.
> - $r$ — the rank of the target matrix.
> - $c$, $C$ — numerical constants of the proposition, independent of the problem sizes.
> - $\mathrm{F}$ — the label of the Frobenius norm: $\lVert \cdot \rVert_{\mathrm{F}}$ is the Frobenius norm of a matrix.

```quote
###### Proposition 13.

Consider the setting of Theorem 1, and consider label noise SGD applied directly to $M$, [...] where $i_{k}$ is sampled uniformly from $\{1,\ldots,n\}$ and $\xi_{k}\in\{-\sigma,+\sigma\}$. There exist numerical constants $c,C>0$ such that, with probability at least $1-Ce^{-cn}$ over the sensing matrices, for any step-size $\eta$, [...]

$$\left\lVert M_{k}-M_{\star}\right\rVert_{\mathrm{F}}\geq\frac{1}{\sqrt{8}}\left\lVert M_{0}-M_{\star}\right\rVert_{\mathrm{F}}\qquad\text{for all }k\geq 0.$$
```

## Proof

Appendix B.6 of the source. Every update lies in the span of the sensing matrices, so the component of $M_k - M_\star$ orthogonal to that span never changes; for Gaussian sensing the span is a uniformly random $n$-dimensional subspace of $\mathbb{R}^{d_1 d_2}$, and chi-square concentration shows that, with high probability, it keeps at least $1/\sqrt{8}$ of the Frobenius norm of any fixed matrix, from which the bound follows.

## Remarks

- This is the reason the separation of [[Label-noise SGD recovers a low-rank matrix that gradient descent does not]] needs the two-layer parameterization: the source writes that label noise SGD "does not achieve meaningful recovery for any step-size" on the single-layer model, and suggests that it is the combination of label noise with over-parameterization that leads to implicit regularization and generalization (Section 2.2 of [[stephanovitch2026label]]).
- The bound holds for every step size, including arbitrarily large ones, and is independent of the noise magnitude $\sigma$.
- The exclusion is about the algorithm and the parameterization together: with the same measurements and the same algorithm, the two-layer model recovers the target (part (b) of the separation theorem).