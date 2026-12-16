---
type: assumption
summary: The stochastic extragradient step size exceeds twice the strong monotonicity parameter of the finite-sum zero-sum game.
axis: algorithm
source: "[[chavdarova2019reducing]]"
locator: "Theorem 1"
uses: ["[[Independent-sample stochastic extragradient]]"]
review: draft
---

For the finite-sum zero-sum game that is $\varepsilon/2$-strongly monotone, the stochastic extragradient step size satisfies $\eta>\varepsilon$. This is the step-size regime in which the divergence theorem of [[chavdarova2019reducing]] holds; in the proof with $n=2$ and minibatches of size one, the conclusion further requires each minibatch to have size at most half the data set.

```quote
#### Theorem 1 (Noise may induce divergence) .

For any $\epsilon\geq 0$ There exists a zero-sum $\frac{\epsilon}{2}$-strongly monotone stochastic game such that if ${\bm{\omega}}_{0}\neq{\bm{\omega}}^{*}$, then for any step-size $\eta>\epsilon$, the iterates $({\bm{\omega}}_{t})$ computed by the stochastic extragradient method diverge geometrically, i.e., there exists $\rho>0,$ such that $\mathbb{E}[\|{\bm{\omega}}_{t}-{\bm{\omega}}^{*}\|^{2}]>\|{\bm{\omega}}_{0}-{\bm{\omega}}^{*}\|^{2}(1+\rho)^{t}$.
```

> [!notation]
> - $\varepsilon$ — twice the strong-monotonicity parameter of the finite-sum zero-sum game, which is $\varepsilon/2$.

## Remarks

- Since $\varepsilon$ can be arbitrarily small, the divergence region includes arbitrarily small positive step sizes for games whose strong-monotonicity parameter $\varepsilon/2$ is small.
- The related example for a single sample and a step size above zero is discussed in the proof in Appendix C.1 of [[chavdarova2019reducing]].
