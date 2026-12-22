---
type: assumption
summary: The excess squared loss of the infinitely wide network decays along its training so fast that the integral of its square root over all time is finite, as it is for a decay faster than the inverse square of the time.
axis: trajectory
source: "[[glasgow2026uniform]]"
locator: "Section 4.1, Theorem 2 and Corollary 6"
review: draft
---

Let $\rho_t$ be the distribution of the neurons in the [[Mean-field limit (definition)|mean-field limit]] of a two-layer network at training time $t$, and let $f_{\rho_t}$ be the function that it computes. Let $\mathcal{L}_t$ be the squared loss of $f_{\rho_t}$ on the whole data distribution minus the smallest squared loss that any function has there. The condition is

$$J=\int_0^\infty\sqrt{\mathcal{L}_t}\,\mathrm{d}t<\infty .$$

It holds if $\mathcal{L}_t\leq\max(1,\,t+1-t_{\mathrm{b}})^{-\kappa}$ for some power $\kappa>2$ and some burn-in time $t_{\mathrm{b}}$, during which the loss need not fall. The value of $J$ then grows with $t_{\mathrm{b}}$.

> [!notation]
> - $\rho$ — a probability distribution on the parameter space.
> - $J$ — the integral of the square root of this loss over all training times.
> - $\kappa$ — the power with which the loss decays.
> - $t_{\mathrm{b}}$ — the burn-in time, before which the loss may stay on a plateau.

```quote
A key takeaway of our result is that whenever the convergence rate of the mean-field, population-loss dynamics is faster than $t^{-2}$, we can attain a loss of $\epsilon$ with only $\operatorname{poly}(d/\epsilon)$ neurons, training samples, and GD steps.
```

## Remarks

- This is a condition on the outcome of training and not on the setup. The source assumes it and does not derive it from properties of the data, the target or the initialization.
- It implies that the excess loss tends to zero and that some distribution of neurons computes the regression function exactly (Lemma 5 of the source).
- The source writes the integral as `S` and the power as `c`.
- The source measures the integral in simulations with ReLU units. They run for a finite time and suggest that it converges for targets that are smooth enough, and in $128$ input dimensions for every target that was tried. For the least smooth target in two input dimensions, and for a target whose neurons have a singular distribution, it does not seem to converge, although the loss still goes to zero (Section 5).
- The source says that many tasks do not have so fast a decay, as empirical scaling laws show (Section 6).
