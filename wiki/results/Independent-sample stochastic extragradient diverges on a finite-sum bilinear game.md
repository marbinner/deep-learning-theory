---
type: result
summary: For every nonnegative parameter epsilon, there is a finite-sum zero-sum game that is epsilon/2-strongly monotone and on which stochastic extragradient with independent minibatches and step size above epsilon diverges geometrically.
rigor: proved
kind: theorem
provenance: published
source: "[[chavdarova2019reducing]]"
locator: "Theorem 1, proved in Appendix C.1"
assumes: ["[[Two-player zero-sum game]]", "[[Independent-sample stochastic extragradient]]", "[[The initial point is not the equilibrium]]", "[[The stochastic extragradient step size exceeds twice the strong monotonicity parameter]]"]
independent-of: [data, target, architecture, regime]
about: ["[[Noise in alternating gradient updates]]", "[[Min-max optimization]]"]
review: draft
---

For every $\varepsilon\ge0$, consider the finite-sum [[Two-player zero-sum game|zero-sum game]] over $u,v\in\mathbb{R}^n$

$$\min_u\max_v\;\frac{1}{n}\sum_{i=1}^n\left(\frac{\varepsilon}{2}u_i^2+u^\top A_i v-\frac{\varepsilon}{2}v_i^2\right),$$

where $A_i$ has entry $1$ at $(i,i)$ and zero elsewhere. The game is $\varepsilon/n$-strongly monotone (hence $\varepsilon/2$-strongly monotone when $n=2$, as the theorem sets) and its equilibrium is the origin. Run [[Independent-sample stochastic extragradient]] with independent minibatches $\mathcal{I}$ and $\mathcal{J}$ drawn without replacement for the update and extrapolation steps, with step size $\eta$ satisfying [[The stochastic extragradient step size exceeds twice the strong monotonicity parameter]], and start at [[The initial point is not the equilibrium|a point other than the equilibrium]]. When the minibatch size satisfies $2|\mathcal{I}|\le n$ (the theorem takes $n=2$ and $|\mathcal{I}|=1$), there is $\rho>0$ such that the expected squared distance from the equilibrium grows geometrically:

$$\mathbb{E}\left[\lVert(u_t,v_t)\rVert^2\right]>\lVert(u_0,v_0)\rVert^2(1+\rho)^t.$$

```quote
#### Theorem 1 (Noise may induce divergence) .

For any $\epsilon\geq 0$ There exists a zero-sum $\frac{\epsilon}{2}$-strongly monotone stochastic game such that if ${\bm{\omega}}_{0}\neq{\bm{\omega}}^{*}$, then for any step-size $\eta>\epsilon$, the iterates $({\bm{\omega}}_{t})$ computed by the stochastic extragradient method diverge geometrically, i.e., there exists $\rho>0,$ such that $\mathbb{E}[\|{\bm{\omega}}_{t}-{\bm{\omega}}^{*}\|^{2}]>\|{\bm{\omega}}_{0}-{\bm{\omega}}^{*}\|^{2}(1+\rho)^{t}$.
```

> [!notation]
> - $u,v$ — the two players' strategy vectors in $\mathbb{R}^n$; the source writes `\bm{\theta}`, `\bm{\varphi}`.
> - $A_i$ — the diagonal matrix with a single one at position $(i,i)$.
> - $\mathcal{I}$, $\mathcal{J}$ — the minibatches used for the update and extrapolation steps.
> - $\rho$ — the geometric divergence rate.
> - $Q$ — the squared norm of the iterate pair.
> - $\varepsilon$ — the parameter of the game; its strong-monotonicity parameter is $\varepsilon/n$, which is $\varepsilon/2$ when $n=2$ as the theorem sets.

## Proof

Appendix C.1 of [[chavdarova2019reducing]] computes the conditional expectation of $Q_t=\lVert(u_t,v_t)\rVert^2$. The probability that a given coordinate belongs to both independently sampled minibatches is $|\mathcal{I}|^2/n^2$ (so for $|\mathcal{I}|=1$ the two minibatches intersect with probability $1/n$); when $2|\mathcal{I}|\le n$, the drift term from the update dominates and $\mathbb{E}[Q_{t+1}]>(1+\rho)\mathbb{E}[Q_t]$ for $\eta>\varepsilon$.

## Remarks

- The source notes that full-batch extragradient converges on the same finite-sum game; the divergence is induced by the stochastic minibatch estimates, whose variance grows with the norm of the iterates.
- The theorem is about stochastic extragradient, which updates both players from an extrapolated point; it is not a theorem about the alternating update AltSGD. The paper separately observes empirically that AltSGD fails on a related finite-sum game ([[Chavdarova's averaged alternating stochastic update fails on their finite-sum bilinear problem]]).
