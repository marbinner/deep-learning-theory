---
type: assumption
summary: "The starting vector of tensor power iteration has a correlation with the planted vector that is at least a given power of the signal-to-noise ratio over the operator norm of the noise."
axis: initialization
source: "[[montanari2014statistical]]"
locator: "Theorem 6, Eq. (42) and Eq. (45)"
models: ["[[Tensor PCA]]"]
review: draft
---

The starting vector $v^{\mathrm{init}}$ of [[Tensor power iteration]] on a [[Spiked tensor model]] of order $k$ in dimension $d$ has initial correlation

$$\tau_0 = \frac{\langle v^{\mathrm{init}}, v^\star \rangle}{\lVert v^{\mathrm{init}} \rVert}$$

with the planted vector at least

$$\tau_0 \;\ge\; \Bigl[\frac{(k-1)\,\lVert Z \rVert_{\mathrm{op}}}{\beta}\Bigr]^{1/(k-1)},$$

where $\beta$ is the signal-to-noise ratio and $\lVert Z \rVert_{\mathrm{op}}$ the operator norm of the noise tensor. For standard normal noise, where $\lVert Z \rVert_{\mathrm{op}}$ concentrates around $\mu_k$, the same condition reads $\tau_0 \ge \beta^{-1/(k-1)} (1+o_k(1))$, which tends to zero as $\beta$ grows and is of order one when $\beta$ is of order $\mu_k$.

```quote
Then for all $t\geq t_{0}(k)$, the power iteration estimator satisfies [...] If $\mathbf{Z}$ is a standard normal noise tensor, then conditions (41), (41) are satisfied with high probability provided [...] $\displaystyle\frac{\langle{\mathbf{y}},\mathbf{v_{0}}\rangle}{\|{\mathbf{y}}\|_{2}}$ $\displaystyle\geq\left[\frac{k\mu_{k}}{\beta}\right]^{1/(k-1)}=\beta^{-1/(k-1)}\,\big(1+o_{k}(1)\big)\,.$
```

> [!notation]
> - $\tau_0$ — the initial correlation, the correlation of the starting vector of tensor power iteration with the planted vector.
> - $\mu_k$ — the limit of the operator norm of the noise tensor of order $k$ at zero signal-to-noise ratio, of order $\sqrt{k\log k}$.
> - $\mathrm{op}$ — the operator norm of a matrix or of a tensor, written as a subscript on the norm.

## Remarks

- The source writes the condition with `y` for the starting vector, `v_0` for the planted vector and `‖Z‖_op` for the operator norm of the noise; this note writes $v^{\mathrm{init}}$, $v^\star$ and $\lVert Z \rVert_{\mathrm{op}}$.
- This is the condition that [[Tensor power iteration reaches a small loss once the signal-to-noise ratio and the initial correlation are large enough]] asks of the start, and the reason the source calls power iteration impractical without side information: "In general we cannot assume that an initialization satisfying the conditions of Theorem 6" (Section 4.1).
- The exponent $1/(k-1)$ is what the proof gives; the source's heuristic for one step of the iteration, Eq. (48) of its Section 4.1, says the correlation grows only when $\beta \tau_0^{k-2} \gtrsim 1$, so the exponent "can at best [be] replaced by $-1/(k-2)$". The condition is therefore a sufficient one, not a threshold.
- A uniform random vector on the sphere in dimension $d$ has a correlation of order $d^{-1/2}$ with the planted vector, so the condition fails for every $\beta$ that grows slower than $d^{(k-1)/2}$: this is the case [[A uniform initialization of tensor power iteration needs a growing signal-to-noise ratio]] states.