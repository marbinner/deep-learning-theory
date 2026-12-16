---
type: result
summary: On a stochastic bilinear game, same-sample stochastic extragradient with a suitable constant step size and uniform iteration averaging has expected squared error of order 1/K plus 1/K squared.
rigor: proved
kind: theorem
provenance: published
source: "[[li2022convergence]]"
locator: "Section 3, Theorem 3.1, proved in Appendix D.1"
assumes: ["[[Stochastic bilinear game]]", "[[Same-sample stochastic extragradient]]", "[[The stochastic bilinear game is square]]"]
independent-of: [data, target, architecture, initialization]
about: ["[[Noise in alternating gradient updates]]", "[[Min-max optimization]]"]
review: draft
---

Consider a square [[Stochastic bilinear game]] satisfying the moment and independence conditions of Assumptions 2.1 and 2.2 of [[li2022convergence]], with equal dimensions, as [[The stochastic bilinear game is square|required by Theorem 3.1]]. Run [[Same-sample stochastic extragradient]] with constant step size chosen as in Eq. (7) of the source for any fixed step-size factor $\alpha\in(0,1)$, and let $\bar u_K,\bar v_K$ be the uniform averages of the first $K+1$ iterates, $\frac{1}{K+1}\sum_{t=0}^{K}(u_t,v_t)$. Then for every $K\ge1$,

$$\mathbb{E}\left[\lVert\bar u_K\rVert^2+\lVert\bar v_K\rVert^2\right]\le\tau_1\frac{\lVert u_0\rVert^2+\lVert v_0\rVert^2}{(K+1)^2}+\tau_2\frac{\varsigma^2}{K+1},$$

where $\tau_1,\tau_2$ are constants depending on the noise moments and the coupling matrix, and $\varsigma$ (the source's `\sigma_{\mathbf{g}}`) is the square root of the bound on the mean-square intercept noise, so $\varsigma^2$ bounds the expected sum of the squared norms of the two intercept vectors. The leading term is of order $1/K$, so the averaged iterate converges to the equilibrium in expected squared distance at rate $O(1/\sqrt K)$ in norm.

```quote
#### Theorem 3.1 (SEG Averaged Iterate)

Let Assumptions 2.1 and 2.2 hold with $n=m$.
Prescribing an $\alpha\in(0,1)$, when the step size $\eta$ is chosen as $\hat{\eta}_{\mathbf{M}}(\alpha)$ as defined in Eq. (7), we have for all $K\geq 1$ the following convergence bound for the averaged iterate:

$\displaystyle{\displaystyle\mathbb{E}}\big[\|\overline{\mathbf{x}}_{K}\|^{2}+\|\overline{\mathbf{y}}_{K}\|^{2}\big]$

(8)

$\displaystyle\leq\,\,\tau_{1}\cdot\frac{\|\mathbf{x}_{0}\|^{2}+\|\mathbf{y}_{0}\|^{2}}{\color[rgb]{1,0,0}(K+1)^{2}}+\tau_{2}\cdot\frac{\sigma_{\mathbf{g}}^{2}}{\color[rgb]{1,0,0}K+1},$
```

> [!notation]
> - $u_t$, $v_t$ — the two players' strategy vectors at step $t$; the source writes `\mathbf{x}_t`, `\mathbf{y}_t`.
> - $\bar u_K$, $\bar v_K$ — their uniform averages over the first $K+1$ iterates.
> - $\varsigma$ — the square root of the bound on the mean-square intercept noise; the source writes `\sigma_{\mathbf{g}}`.
> - $\alpha$ — the step-size factor in $(0,1)$.
> - $\tau_1$, $\tau_2$ — the source's constants determined by the moment bounds and the coupling matrix.

## Proof

Appendix D.1 of [[li2022convergence]] analyzes the same-sample extragradient recursion for the bilinear game, decomposes the squared error into an initialization part and a stochastic-noise part, and telescopes the resulting inequality with the specified constant step size.

## Remarks

- The result is for the averaged iterate. Appendix A of the same paper (Theorems A.1 and A.2) shows that the last iterate of same-sample SEG on the same class of stochastic bilinear games contracts only to a fixed noise-dependent neighborhood and cannot be driven to the equilibrium in expectation by an admissible diminishing step-size sequence in general.
- The theorem assumes bounded moments of the random coupling matrices and intercepts and independence of the matrix and intercept noise; these are satisfied in some statistical bilinear models but not for a general nonlinear GAN.
