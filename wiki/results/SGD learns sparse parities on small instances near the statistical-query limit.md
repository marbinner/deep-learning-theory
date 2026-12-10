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

Let a [[Two-layer ReLU network with a bias and an unnormalized readout|two-layer ReLU network with a bias and an unnormalized readout]] be trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[Linear hinge loss|linear hinge loss]] and the [[Uniform Xavier initialization|uniform Xavier initialization]] on the $(d,k)$-sparse parity problem, in the online setting with a fresh batch at every step. On the instances with $d \in \{10, 20, 30\}$ and $k \in \{2, 3, 4\}$, it reaches perfect accuracy on a validation batch in at most $c_0\,d^{\alpha k}$ steps, for small constants $c_0$ and $\alpha$ that depend on the architecture, and in at most $10^{5}$ steps. Success is not certain: it occurs in at least $20\%$ of $25$ random trials, for at least one learning rate in $\{10^{-3}, 10^{-2}, 10^{-1}, 1\}$.

```quote
All of the networks listed above were observed to successfully learn sparse parities in a variety of settings. We summarize our findings as follows: for all combinations of $n\in\{10,20,30\}$, $k\in\{2,3,4\}$, batch sizes $B\in\{1,2,4,\ldots,1024\}$, initializations $\{$uniform, Gaussian, Bernoulli$\}$, loss functions $\{$hinge, square, cross entropy$\}$, and architecture configurations $\{\text{(i)},\text{(ii)},\ldots,\text{(xv)}\}$, SGD solved the parity problem (with $100\%$ accuracy, validated on a batch of $2^{13}$ samples) in at least $20\%$ of $25$ random trials, for at least one choice of learning rate $\eta\in\{0.001,0.01,0.1,1\}$. The models converged in $t_{c}\leq c\cdot n^{\alpha k}\leq 10^{5}$ steps, for small architecture-dependent constants $c,\alpha$ (see Appendix C).
```

> [!notation]
> - $c_0$ — a constant in the bound on the number of steps, which depends on the architecture.
> - $\alpha$ — the exponent in the bound on the number of steps, so that the number of steps is at most $c_0\,d^{\alpha k}$.

## Method

The source draws a fresh batch of examples at every step and evaluates accuracy on a batch of $2^{13}$ samples. The trials cover $d \in \{10, 20, 30\}$, $k \in \{2, 3, 4\}$, batch sizes from $1$ to $1024$, the initializations uniform, Gaussian and Bernoulli, the hinge, square and cross-entropy losses, and fifteen architecture configurations. The statement here restricts the conditions to the two-layer network with the linear hinge loss and the uniform Xavier initialization, which are among the settings tried. The constants $c_0$ and $\alpha$ are fitted to the small instances, and the source reports that the exponent worsens for larger numbers of bits.

## Remarks

- The exponent $\alpha$ is small but positive, so the number of steps grows with both $d$ and $k$; the source reports the fit in Figure 9 and Figure 10.
- The source notes that a learner that enumerates subsets would need $2^{\Omega(d)}$ steps, while this scaling is near the $\Omega(d^{k})$ lower bound for statistical query algorithms (Section 1 and Section 3).
- The statement is about small instances with $k \le 4$; the source reports that the power law does not continue indefinitely for larger $d$.