---
type: result
summary: A procedure that propagates cumulants estimates the expected output of a wide random multilayer perceptron over Gaussian inputs to a target mean squared error in the time sampling takes.
rigor: proved
kind: theorem
provenance: published
source: "[[wu2026estimating]]"
locator: "Theorem 5.1"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Gaussian initialization of a fully connected network]]", "[[Width and input dimension grow together]]"]
independent-of: [target, objective]
about: ["[[Neural network Gaussian process]]"]
review: draft
---

Let a [[multilayer perceptron]] of depth $L$ have no biases, polynomial activation functions, and the [[Gaussian initialization of a fully connected network]] with $\sigma_w^2 = 2$ and $\sigma_b^2 = 0$, with every width equal to the input dimension ([[width and input dimension grow together]]), and write $M_\theta$ for the function it computes with parameters $\theta$. Let $x \sim \mathcal{N}(0, I_m)$ be a random input ([[isotropic Gaussian covariates]]). Then there is an estimation procedure $\mathcal{G}(\theta, \tau)$ such that, for every target mean squared error $0 < \tau \le 1$ that is at least a fixed inverse power of the width for all large enough $m$, and every output index $i$,

$$\mathbb{E}_\theta\left[\left(\mathcal{G}(\theta, \tau)_i - \mathbb{E}_x\left[M_\theta(x)_i\right]\right)^2\right] = O(\tau)$$

as $m \to \infty$, and $\mathcal{G}(\theta, \tau)$ runs in time $O(m^2/\tau)$. The expectation outside is over the random weights. The procedure is cumulant propagation: it tracks the cumulants of each layer up to the maximum order $q$, the smallest integer with $1/m^q \le \tau$, and returns the estimated mean of the output.

```quote
Fix an integer $L\geq 0$ and polynomial activation functions $\phi_{1},\dots,\phi_{L}$. Given weights $\boldsymbol{\theta}\in\mathbb{R}^{\left(L+1\right)\times n\times n}$ drawn independently from $\mathcal{N}\left(0,\frac{2}{n}\right)$ for an integer $n\geq 1$, write $M_{\boldsymbol{\theta}}:\mathbb{R}^{n}\to\mathbb{R}^{n}$ for the MLP with $L$ hidden layers, width $n$, activation functions $\phi_{1},\dots,\phi_{L}$ and weights $\boldsymbol{\theta}$. Then there is an estimation procedure $\mathbb{G}\left(\boldsymbol{\theta},\varepsilon\right)$ such that for every noticeable55 5 This means that for some $k\geq 0$, $\varepsilon\!\left(n\right)\geq\frac{1}{n^{k}}$ for all sufficiently large $n$ (Goldreich, 2005, Chapter 1.2). function $0<\varepsilon\!\left(n\right)\leq 1$ and every output index $i$, as $n\to\infty$,

$$\mathbb{E}_{\boldsymbol{\theta}}\!\left[\left(\mathbb{G}\!\left(\boldsymbol{\theta},\varepsilon\!\left(n\right)\right)_{i}-\mathbb{E}_{X\sim\mathcal{N}\left(0,\mathbf{I}_{n}\right)}\left[M_{\boldsymbol{\theta}}\left(X\right)\right]_{i}\right)^{2}\right]=O\!\left(\varepsilon\!\left(n\right)^{2}\right)$$

and $\mathbb{G}\!\left(\boldsymbol{\theta},\varepsilon\right)$ runs in time $O\!\left(\frac{n^{2}}{\varepsilon^{2}}\right)$.
```

> [!notation]
> - $\tau$ — the target mean squared error of the estimate.
> - $M_\theta$ — the function that the network computes with parameters $\theta$.
> - $\mathcal{G}$ — the estimation procedure whose existence the theorem asserts.
> - $q$ — the maximum order of the cumulants that the procedure tracks.

## Proof

In the source, Theorem 5.1, proved in Appendix S.2 for the polynomial algorithm and adapted to the Hermite-based algorithms in Appendix S.5. The error of the estimated cumulants is of order $m^{-q/2}$ at every layer, by induction over the layers and Proposition S.2.12; applying it to the first cumulant of the output gives the mean squared error, and tracking cumulants up to order $q$ costs $O(m^{q+1})$ per layer, which is $O(m^2/\tau)$ for the $q$ that the target fixes.

## Remarks

- The source writes `n` for the width, and this wiki writes $m$. It states the theorem with a tolerance `ε` whose square is the mean squared error, so that its bounds on the error and on the time, in which `ε` enters squared, are the bounds $O(\tau)$ and $O(m^2/\tau)$ above with $\tau$ in place of that square. The time $O(m^2/\tau)$ is the same order as the time of Monte Carlo sampling with $1/\tau$ samples, since one forward pass costs of order $m^2$ (Section 2.3). The source says the basic version therefore matches sampling rather than beating it.
- The theorem is stated for polynomial activation functions. The source says it believes the result extends to measurable, polynomially bounded activations but does not carry the proof out (Section S.6).
- The procedure takes the weights of one network as its input, and the guarantee is averaged over the weights. It estimates the expected output over a Gaussian input, which the source notes can be read as the expected loss under a linear loss on the output (Section 2.2); it is not an estimate of the loss on a dataset, and the source does not claim it for trained weights.
