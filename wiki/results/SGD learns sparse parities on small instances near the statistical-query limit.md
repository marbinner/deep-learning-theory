---
type: result
summary: "On small sparse parity instances, SGD on a two-layer network reaches perfect accuracy in a number of steps that grows as the number of bits to a power proportional to the parity degree."
rigor: empirical
provenance: published
source: "[[barak2022hidden]]"
locator: "Section 3.1"
models: ["[[Two-layer network]]"]
assumes: ["[[Two-layer ReLU network with a bias and an unnormalized readout]]", "[[Sparse parity (definition)]]", "[[Linear hinge loss]]", "[[Stochastic gradient descent (definition)]]", "[[Uniform Xavier initialization]]"]
about: ["[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let a [[Two-layer ReLU network with a bias and an unnormalized readout|two-layer ReLU network with a bias and an unnormalized readout]] be trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[Linear hinge loss|linear hinge loss]] and the [[Uniform Xavier initialization|uniform Xavier initialization]] on the $(d,k)$-sparse parity problem, in the online setting with a fresh batch at every step. On the instances with $d \in \{10, 20, 30\}$ and $k \in \{2, 3, 4\}$, in the trials that converged, the number of steps is at most $c_0\,d^{\alpha k}$ and at most $10^{5}$, for small architecture-dependent constants $c_0$ and $\alpha$. Success is not certain: it occurs in at least $20\%$ of $25$ random trials, for at least one learning rate in $\{10^{-3}, 10^{-2}, 10^{-1}, 1\}$, and for the two-layer networks of the minimum width that represent a $k$-sparse parity, only for batch sizes of at least $16$.

```quote
All of the networks listed above were observed to successfully learn sparse parities in a variety of settings. We summarize our findings as follows: for all combinations of $n\in\{10,20,30\}$, $k\in\{2,3,4\}$, batch sizes $B\in\{1,2,4,\ldots,1024\}$, initializations $\{$uniform, Gaussian, Bernoulli$\}$, loss functions $\{$hinge, square, cross entropy$\}$, and architecture configurations $\{\text{(i)},\text{(ii)},\ldots,\text{(xv)}\}$, SGD solved the parity problem (with $100\%$ accuracy, validated on a batch of $2^{13}$ samples) in at least $20\%$ of $25$ random trials, for at least one choice of learning rate $\eta\in\{0.001,0.01,0.1,1\}$. The models converged in $t_{c}\leq c\cdot n^{\alpha k}\leq 10^{5}$ steps, for small architecture-dependent constants $c,\alpha$ (see Appendix C).
```

> [!notation]
> - $c_0$ — a constant in the bound on the number of steps, which depends on the architecture.
> - $\alpha$ — the exponent in the bound on the number of steps, so that the number of steps is at most $c_0\,d^{\alpha k}$.

## Method

The source draws a fresh batch of examples at every step and evaluates accuracy on a batch of $2^{13}$ samples. The trials cover $d \in \{10, 20, 30\}$, $k \in \{2, 3, 4\}$, batch sizes from $1$ to $1024$, the initializations uniform, Gaussian and Bernoulli, the hinge, square and cross-entropy losses, and fifteen architecture configurations. The statement here restricts the conditions to the two-layer network with the linear hinge loss and the uniform Xavier initialization, which are among the settings tried. The coarse fit of the summary sentence is the one the source describes in Appendix D.2: the smallest $\alpha$ such that the convergence time is at most a constant times $(n-n_0)^{\alpha}$, with $n_0 = 9$ so that the constant is the time at $n = 10$ (Figure 9); the summary of Section 3.1 states it as the convergence time at most a constant times $n^{\alpha k}$ and at most $10^{5}$. The source reports that the exponent worsens for larger numbers of bits. The source also reports that for the two-layer networks of the minimum width that represent a $k$-sparse parity (the settings it marks `(*i)` and `(*ii)`, of width $k$), the positive results held only for batch sizes $B \ge 16$ (Section 3.1).

## Remarks

- The exponent $\alpha$ is small but positive, so the number of steps grows with both $d$ and $k$; the source reports the fit in Figure 9 and Figure 10.
- The source expects a random search over subsets to take $2^{\Omega(d)}$ steps and reports that the observed convergence time does not, while the scaling is near the $\Omega(d^{k})$ lower bound for statistical query algorithms (Section 1 and Section 3.2).
- The statement is about small instances with $k \le 4$; the source reports that the power law does not continue indefinitely for larger $d$.