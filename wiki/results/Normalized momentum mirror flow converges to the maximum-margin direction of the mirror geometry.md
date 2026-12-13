---
type: result
summary: Normalized momentum mirror flow on separable linear classification converges in direction to the maximum-margin direction of the mirror geometry, with a Bregman directional error and a margin gap at rates the homogeneity degree sets.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2026implicit]]"
locator: "Theorem 1"
assumes: ["[[Linearly separable data]]", "[[Infinite training time]]", "[[Linear predictor]]", "[[Smooth decreasing loss with an exponential tail]]", "[[Absolutely homogeneous smoothed mirror potential]]", "[[Normalized momentum mirror flow]]", "[[Inputs of bounded dual norm]]"]
independent-of: [initialization]
models: []
uses: ["[[Maximum-margin direction of the mirror geometry]]"]
shows: ["[[Implicit bias]]"]
review: draft
---

Let the data be [[linearly separable data]] with inputs of [[Inputs of bounded dual norm|bounded dual norm]], let the loss satisfy [[smooth decreasing loss with an exponential tail]], and let the mirror geometry be a smoothed absolutely homogeneous potential of degree $L \ge 2$ as in [[Absolutely homogeneous smoothed mirror potential]]. Let $(\theta(t), m(t))$ be any global solution of [[Normalized momentum mirror flow]] with finite initial value. Then the normalized weights $w(t) / \lVert w(t) \rVert_\psi$ converge in direction to the [[Maximum-margin direction of the mirror geometry|maximum-margin direction]] $u$ of the mirror norm, with a Bregman directional error and a margin gap that vanish at the rates

$$D_\psi\!\left(u, \frac{w(t)}{\lVert w(t) \rVert_\psi}\right) = O\left(\rho_L(t)\right), \qquad 0 \le \gamma_\psi - \min_i y_i \left\langle x_i, \frac{w(t)}{\lVert w(t) \rVert_\psi} \right\rangle = O\left(\sqrt{\rho_L(t)}\right),$$

where

$$\rho_L(s) = \begin{cases} \dfrac{\log(\mathrm{e}+s)}{1+s} & L = 2, \\ (1+s)^{-1/(L-1)} & L > 2 . \end{cases}$$

Up to logarithmic factors these rates are $\widetilde{O}(t^{-1/(L-1)})$ and $\widetilde{O}(t^{-1/(2(L-1))})$, for every moving-average time scale of the flow.

```quote
#### Theorem 1 .

Assume that Assumptions 1, 2, 3 and 4 hold.
Let $(\theta,m):[0,\infty)\to\mathbb{R}^{d}\times\mathbb{R}^{d}$ be any global $C^{1}$ dual solution of (6) with finite initial value $(\theta(0),m(0))$.
Then

$$D_{\psi}\left(u,\frac{w(t)}{\left\lVert w(t)\right\rVert_{\psi}}\right)=O\left(\rho_{L}(t)\right),$$

(8)

and

$$0\leq\widehat{\gamma}-\min_{i}y_{i}\left\langle x_{i},\frac{w(t)}{\left\lVert w(t)\right\rVert_{\psi}}\right\rangle=O\left(\sqrt{\rho_{L}(t)}\right),$$

(9)

where

$$\rho_{L}(s):=\begin{cases}\dfrac{\log(\mathrm{e}+s)}{1+s},&L=2,\\[6.0pt]
(1+s)^{-1/(L-1)},&L>2.\end{cases}$$

(10)
```

> [!notation]
> - $\rho_L$ — the rate scale of the theorem, a function of time that the homogeneity degree $L$ sets: logarithmic over linear at $L = 2$ and a power $-1/(L-1)$ above it.
> - $D_\psi$ — the Bregman divergence with respect to $\psi$, as in [[Mirror descent]].
> - $u$ — the maximum-margin direction of the mirror geometry, as [[Maximum-margin direction of the mirror geometry]] declares it; the source's margin of one example, which this note does not use, is written $y_i w^\top x$ here.
> - $\psi$ — the smoothed mirror potential of [[Absolutely homogeneous smoothed mirror potential]], not the margin loss of [[Smooth decreasing loss with an exponential tail]], which the loss of this statement satisfies.

## Proof

In the source, Theorem 1, proved in its Appendix C, Section C.2. The proof compares the flow with a moving point $(R(t)+\lambda)u$ on the maximum-margin ray, where $R(t)$ is the running maximum of the mirror norm of the weights, and differentiates the Bregman divergence to that point; the two cross terms the momentum creates are controlled through the exact identity $m = b - \tau \dot m$ (its Lemmas C.4 and C.5), and the proof then shows that the norm of the weights and its running maximum grow at the same rate, which transfers the bound from the running maximum to the weights.

## Remarks

- The rate depends on the moving-average time scale only through the hidden constants: every time scale gives the same direction, the same margin and the same rate scale (the source's Remark 1).
- The result is for the smoothed potential $\psi$; the base potential is covered only through the $O(\varepsilon)$ transfer of [[Normalized momentum mirror descent selects the same maximum-margin direction as momentum-free descent]], whose Corollary 2 the source states.
- The Euclidean geometry is the case $L = 2$, where the direction $u$ is the [[maximum-margin classifier|maximum-margin classifier's]] direction; the discrete analogue for gradient descent on the same data is [[Gradient descent on separable data converges to the maximum-margin direction]], whose logarithmic-in-time convergence here appears as the rate $\log(\mathrm{e}+t)/(1+t)$ at $L = 2$.
- The theorem says nothing about the trajectory between the start and the limit: it bounds the error only for all sufficiently large $t$, the meaning of the $O$ the source states.