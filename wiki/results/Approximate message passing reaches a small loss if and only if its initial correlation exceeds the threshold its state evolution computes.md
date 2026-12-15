---
type: result
summary: "Approximate message passing on a spiked tensor reaches a loss of order one over the square of the signal-to-noise ratio when the correlation of its start with the planted vector exceeds a threshold its state evolution computes."
rigor: proved
kind: theorem
provenance: published
source: "[[montanari2014statistical]]"
locator: "Theorem 7, with Proposition 5.1"
models: ["[[Tensor PCA]]"]
assumes: ["[[Spiked tensor model]]", "[[Approximate message passing on a spiked tensor]]", "[[Noisy side information for a spiked tensor]]", "[[Initial correlation of a power iteration start]]"]
uses: ["[[Spike recovery loss]]"]
quantity: ["[[Spike recovery loss]]"]
independent-of: [target, architecture, objective, regime]
review: draft
---

Let $T$ be an observation of a [[Spiked tensor model]] of order $k \ge 3$ and dimension $d$, let $y = \gamma v^\star + z$ be the side information of [[Noisy side information for a spiked tensor]], and let $v^t$ be the iterate of [[Approximate message passing on a spiked tensor]] that starts from $y$. Write $\varepsilon_k(\beta)$ for the largest solution of $(1-\varepsilon)^{k-2}\varepsilon = \beta^{-2}$. If

$$\beta > \omega_k \equiv \sqrt{\frac{(k-1)^{k-1}}{(k-2)^{k-2}}} \sim \sqrt{\mathrm{e}\,k} ,$$

then, almost surely in the dimension,

$$\lim_{t\to\infty} \lim_{d\to\infty} \operatorname{Loss}\bigl(v^t / \lVert v^t \rVert, v^\star \bigr) \le \frac{6}{\beta^2}$$

if and only if

$$\gamma > \sqrt{1/\varepsilon_k(\beta) - 1} .$$

For $k = 3$ and $\beta > 2$ the condition reads $\gamma > \beta\bigl(1/2 - \sqrt{1/4 - 1/\beta^2}\bigr)$, and numerically $\beta > 2.69$ suffices for the correlation of the iterate with the planted vector to reach $0.9$ at $\gamma > 0.45$.

```quote
Then $\mathbf{v}^{t}_{\perp}$ is uniformly random, conditional on its norm. [...] where $\tau_{t}$ is given recursively by letting $\tau_{0}=\gamma$ and, for $t\geq 0$ (we refer to this as to state evolution): [...] Consider the Tensor PCA problem with $k\geq 3$ and [...] Then AMP converges almost surely to a desired local optimum if and only if $\gamma>\sqrt{1/\epsilon_{k}(\beta)-1}$ where $\epsilon_{k}(\beta)$ is the largest solution of $(1-\epsilon)^{(k-2)}\epsilon=\beta^{-2}$, [...] In the special case $k=3$, and $\beta>2$, assuming $\gamma>\beta(1/2-\sqrt{1/4-1/\beta^{2}})$, AMP tends to a desired local optimum. Numerically $\beta>2.69$ is enough for AMP to achieve $\langle\mathbf{v_{0}},\mathbf{\widehat{v}}\rangle\geq 0.9$ if $\gamma>0.45$.
```

> [!notation]
> - $\gamma$ — the strength of the side information, the correlation-free scale of the noisy observation of the planted vector.
> - $z$ — the Gaussian noise of the side information, a standard normal vector of $\mathbb{R}^d$ divided by $\sqrt{d}$.
> - $\varepsilon_k(\beta)$ — the largest solution of $(1-\varepsilon)^{k-2}\varepsilon = \beta^{-2}$; the source writes it `\epsilon_{k}(\beta)`.
> - $\omega_k$ — the signal-to-noise ratio above which the state evolution of approximate message passing has a fixed point above zero, of order $\sqrt{\mathrm{e}\,k}$.
> - $\tau_t$ — the correlation of the $t$-th iterate of approximate message passing with the planted vector, in the limit of large dimension.

## Proof

The source states the state evolution in Proposition 5.1, says its proof follows the approach of Bayati and Montanari, and defers it to a journal publication: the orthogonal part of the iterate is uniformly random conditional on its norm, and the correlation of the iterate with the planted vector tends to $\tau_t$, given by $\tau_{t+1}^2 = \beta^2 (\tau_t^2/(1+\tau_t^2))^{k-1}$ from $\tau_0 = \gamma$. The recursion has a positive fixed point exactly when $\beta$ exceeds $\omega_k$, and the iterate tends to the larger one, which is what puts the loss below $6/\beta^2$ (Appendix D of the source).

## Remarks

- The source writes the dimension `n`, the observed tensor `X`, the planted vector `v_0`, the side information `y`, and `Loss` for the loss; this note writes $d$, $T$, $v^\star$, $y$ and $\operatorname{Loss}$.
- The statement is an equivalence, and it is the converse of [[Tensor power iteration reaches a small loss once the signal-to-noise ratio and the initial correlation are large enough]]: below the threshold the algorithm does not reach a small loss, and the source says so in the introduction of its Section 5, "unless side information is provided about the signal $\mathbf{v_0}$, the AMP estimates remains essentially orthogonal to $\mathbf{v_0}$, for any fixed number of iterations".
- The theorem's loss bound $6/\beta^2$ is the one the source calls a desired local optimum; it is not the loss of the maximum likelihood estimator, and the theorem says nothing about the loss at a ratio $\beta$ below $\omega_k$.
- The condition on $\gamma$ says which side information suffices: the side information is what the algorithm is given ([[Noisy side information for a spiked tensor]]). The source's final remark adds that for $\beta$ above a constant $\beta_k$ the same algorithm asymptotically solves the optimization problem, reaching the operator norm of the observed tensor (Eq. (54) of the source).
- The proof of the state evolution is deferred by the source to a later publication; the statement is marked proved here because the source states it as a theorem of the paper.