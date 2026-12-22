---
type: result
summary: Steps that keep the singular vectors of the full gradient and give them random positive singular values make the smallest squared gradient norm so far fall like one over the number of steps, almost surely.
rigor: proved
kind: theorem
provenance: published
source: "[[shumaylov2026muon]]"
locator: "Theorems 2.3 and 2.5"
assumes: ["[[Objective with a Lipschitz gradient in a unitarily invariant norm]]", "[[Objective bounded below by its smallest value]]", "[[Preconditioned spectral descent]]", "[[Full-batch training]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Steepest descent under a norm]]"]
review: draft
---

Let the objective $\mathcal{L}$ be a function of one weight matrix that is [[Objective bounded below by its smallest value|bounded below]] and has a [[Objective with a Lipschitz gradient in a unitarily invariant norm|gradient with Lipschitz constant $C$ in a unitarily invariant norm]]. Run [[preconditioned spectral descent]] with the exact gradient $G_t$, and draw the new singular values at random: $h_t(s_t) = E_t / \lVert E_t \rVert$, where the entries of $E_t$, one for each of the $r$ singular values, are independent draws from one fixed distribution on the positive numbers. With step size $\eta_t = \zeta / C$ for a constant $\zeta \in (0, 2)$, almost surely

$$\min_{t < T} \, \lVert G_t \rVert_\star^2 = O\Bigl( \frac{1}{T} \Bigr) \quad \text{as } T \to \infty .$$

More generally, suppose that at every step $\langle s, h_t(s) \rangle \ge a_t \lVert s \rVert_\star$ and $\lVert h_t(s) \rVert \le \varrho_t$ for every vector $s$ of positive singular values, with $\sum_t (a_t / \varrho_t)^2 = \infty$. With step sizes $\eta_t = \zeta / (C \varrho_t^2)$, for every $T \ge 1$,

$$\min_{t < T} \, \lVert G_t \rVert_\star^2 \le \frac{C \, \bigl( \mathcal{L}(W_0) - \inf \mathcal{L} \bigr)}{\zeta \, (1 - \zeta/2) \, \sum_{t < T} (a_t / \varrho_t)^2} .$$

The norm of a vector of singular values is the norm of a matrix that has them.

> [!notation]
> - $r$ — the number of singular values of the gradient, the smaller dimension of the weight matrix.
> - $E_t$ — the vector of random positive numbers drawn at step $t$.
> - $\zeta$ — a number between 0 and 2 that sets the step size.
> - $T$ — the number of steps.
> - $s$ — a vector of positive singular values.
> - $a_t$ — the lower bound on the overlap of the new singular values with the old ones at step $t$.
> - $\varrho_t$ — the upper bound on the norm of the new singular values at step $t$.

```quote
Suppose at each iteration $k$, the stochastic mapping is defined specifically as $p_{k}(\sigma)=\frac{E_{k}}{\|E_{k}\|}$, where the entries of $E_{k}$ are i.i.d. samples of a probability distribution on $\mathbb{R}_{>0}$ independent of $k$. [...] If $\alpha_{k}=\frac{\eta}{L_{\mathcal{X}}}$ for any constant $\eta\in(0,2)$, then almost surely, the sequence $\min_{0\leq k<K}\|G_{k}\|_{*}^{2}$ achieves a convergence rate of $\mathcal{O}(1/K)$.
```

## Proof

In the source, Appendix D.1. Along a step that keeps the singular vectors, the first-order change of the objective is minus the step size times the square of the overlap $\langle s_t, h_t(s_t) \rangle$. The overlap is positive for any positive singular values. The Lipschitz bound on the gradient makes the decrease at least a fixed fraction of it, and summing the decreases gives the second bound. For random values the sum in the denominator grows in proportion to $T$ by a law of large numbers.

## Remarks

- The theorem says that the method converges, and nothing about its speed compared with Muon. The source calls it a sanity check and says that the rate is not tight.
- The constant hides the price of the randomness. In the proof the guaranteed overlap comes from the smallest of the $r$ random numbers relative to the size of all of them, so the bound gets worse as the matrix grows.
- The source takes the gradient to have full rank at every step, for simplicity.
- The setting is one weight matrix, the full gradient and no momentum. The step is also scaled by the overlap of the gradient with its direction, which [[Muon]] does not do. The runs in [[Random or inverted singular values in place of Muon's equal ones give nearly the same validation loss on GPT-2]] differ on all of these points.
- A small gradient is reached at some step among the first $T$. The theorem says nothing about the value of the objective there, or about which stationary point it is.
