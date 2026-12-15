---
type: result
summary: "A uniform starting vector on the sphere correlates with the planted direction only to the order d to the minus one half, so tensor power iteration from it needs a signal-to-noise ratio that grows as a power of the dimension."
rigor: heuristic
provenance: published
source: "[[montanari2014statistical]]"
locator: "Section 4.1, Eq. (49) and the comparison with Eq. (42)"
models: ["[[Tensor PCA]]"]
assumes: ["[[Spiked tensor model]]", "[[Tensor power iteration]]"]
uses: ["[[Spike recovery loss]]"]
quantity: ["[[Spike recovery loss]]"]
independent-of: [target, architecture, objective, regime]
review: draft
---

Let $T$ be an observation of a [[Spiked tensor model]] of order $k$ and dimension $d$, and let [[Tensor power iteration]] start from a vector drawn uniformly on the unit sphere. The correlation of that vector with the planted vector is approximately normal with mean zero and variance $1/d$, so it is at least $1/\sqrt{d}$ in absolute value with probability roughly $0.32$. Comparing this with the condition [[Initial correlation of a power iteration start]] asks of the start, the sufficient condition of that theorem then holds with positive probability once

$$\beta \;\ge\; (2d)^{(k-1)/2}\, \lVert Z \rVert_{\mathrm{op}} ,$$

which for standard normal noise, where $\lVert Z \rVert_{\mathrm{op}}$ concentrates around $\mu_k$, is $\beta \ge (2d)^{(k-1)/2} \mu_k$. The source reads its own calculation as a heuristic and suggests that the correct condition should be $\beta \gtrsim d^{(k-2)/2}$.

```quote
If $y$ is a uniformly random vector on the unit sphere, then $\langle\mathbf{v_{0}},{\mathbf{y}}\rangle$ is approximately normal with mean zero and variance $1/n$ . For instance $|\langle\mathbf{v_{0}},{\mathbf{y}}\rangle|\geq 1/\sqrt{n}$ with probability roughly $0.32$ . Comparing this with condition (42), we obtain that a random initialization succeed with positive probability if [...] For standard Gaussian noise, this amounts to requiring $\beta\geq(2n)^{(k-1)/2}\mu_{k}$. The above heuristic analysis suggests that the correct condition should be $\beta\gtrsim n^{(k-2)/2}$.
```

> [!notation]
> - $\mu_k$ — the limit of the operator norm of the noise tensor of order $k$ at zero signal-to-noise ratio, of order $\sqrt{k\log k}$.
> - $\mathrm{op}$ — the operator norm of a matrix or of a tensor, written as a subscript on the norm.

## Derivation

The condition on the start of [[Tensor power iteration reaches a small loss once the signal-to-noise ratio and the initial correlation are large enough]] is that the correlation be at least $[(k-1)\lVert Z \rVert_{\mathrm{op}}/\beta]^{1/(k-1)}$, and a uniform vector on the sphere has a correlation of order $d^{-1/2}$ with any fixed direction. Replacing the correlation by $d^{-1/2}$ in the condition and solving for $\beta$ gives $\beta \ge (2d)^{(k-1)/2} \lVert Z \rVert_{\mathrm{op}}$: the source states the factor $2$ without deriving it. The source's own heuristic for one step, Eq. (48) of its Section 4.1, says the correlation grows only when $\beta \tau_0^{k-2} \gtrsim 1$, which would give the smaller exponent $(k-2)/2$; the source states both and marks the second as what it believes to be correct.

## Remarks

- The source writes the dimension `n`, the starting vector `y` and the operator norm `‖Z‖_op`; this note writes $d$, the starting vector and $\lVert Z \rVert_{\mathrm{op}}$.
- This is a heuristic result: the source derives the exponent $(k-1)/2$ by comparing the size of a uniform correlation with a sufficient condition, not by proving a lower bound, and it writes that its heuristic analysis "suggests that the correct condition should be $\beta\gtrsim n^{(k-2)/2}$". No statement on this page proves that power iteration fails below either exponent.
- The result is about the exponent of the dimension, not about a constant: a uniform start has a correlation of order $d^{-1/2}$, so the ratio at which the sufficient condition of Theorem 6 can hold grows as a power of the dimension. Nothing here says a uniform start fails below it.
- The source draws a consequence for the algorithm: because unfolding needs a smaller ratio than power iteration, it suggests starting power iteration from the estimate of [[Tensor unfolding]] as a warm start (Section 4.2), and its Section 6.3 simulates that warm start.