---
type: result
summary: "Tensor power iteration on a spiked tensor reaches a loss of order the operator norm of the noise over the signal-to-noise ratio once that ratio is large enough and the initial vector correlates with the planted one."
rigor: proved
kind: theorem
provenance: published
source: "[[montanari2014statistical]]"
locator: "Theorem 6"
models: ["[[Tensor PCA]]"]
assumes: ["[[Spiked tensor model]]", "[[Tensor power iteration]]", "[[Initial correlation of a power iteration start]]"]
uses: ["[[Spike recovery loss]]"]
independent-of: [target, architecture, objective, regime]
review: draft
---

Let $T$ be an observation of a [[Spiked tensor model]] of order $k$ and dimension $d$, with noise tensor $Z$ whose operator norm is $\lVert Z \rVert_{\mathrm{op}}$, and let $v^0$ be the starting vector of [[Tensor power iteration]], with initial correlation $\tau_0 = \langle v^0, v^\star \rangle$ with the planted vector. If

$$\beta \ge 2\,\mathrm{e}\,(k-1)\, \lVert Z \rVert_{\mathrm{op}}
\qquad \text{and} \qquad
\tau_0 \ge \Bigl[\frac{(k-1)\lVert Z \rVert_{\mathrm{op}}}{\beta}\Bigr]^{1/(k-1)} ,$$

then for every $t \ge t_0(k)$, for some $t_0$ that depends on the order only,

$$\operatorname{Loss}(v^t, v^\star) \le \frac{2\,\mathrm{e}\, \lVert Z \rVert_{\mathrm{op}}}{\beta} ,$$

where $\operatorname{Loss}$ is the [[Spike recovery loss]]. For the standard normal noise of the model, where $\lVert Z \rVert_{\mathrm{op}}$ concentrates around $\mu_k$, the two conditions hold with high probability once $\beta \ge 6\sqrt{k^3 \log k}\,(1+o_k(1))$ and the initial correlation is at least $\beta^{-1/(k-1)}(1+o_k(1))$.

```quote
The following result establishes convergence criteria for this iteration, first for generic noise $\mathbf{Z}$ and then for standard normal noise (using Lemma 2.1). [...] Then for all $t\geq t_{0}(k)$, the power iteration estimator satisfies [...] If $\mathbf{Z}$ is a standard normal noise tensor, then conditions (41), (41) are satisfied with high probability provided
```

> [!notation]
> - $\lVert Z \rVert_{\mathrm{op}}$ — the operator norm of the noise tensor of the spiked tensor model, as in Eq. (6) of the source.
> - $\tau_0$ — the initial correlation, the correlation of the starting vector of tensor power iteration with the planted vector.
> - $\mu_k$ — the limit of the operator norm of the noise tensor of order $k$ at zero signal-to-noise ratio, of order $\sqrt{k\log k}$.
> - $t_0(k)$ — the number of iterations after which the bound on the loss holds: a number that depends on the order $k$ only.
> - $\tau_t$ — the correlation of the $t$-th iterate of tensor power iteration with the planted vector.

## Proof

The source proves it in Appendix C. Eq. (100) of the proof writes one step of the iteration as the signal $\beta\tau_t^{k-1} v^\star$ along the planted vector plus $Z(v^t)$, whose contribution to the correlation is at most $\lVert Z \rVert_{\mathrm{op}} \lVert v^t \rVert^{k-1}$, and the two conditions of the theorem keep the correlation with the planted vector above a floor at every step, which is what bounds the loss after $t_0(k)$ steps.

## Remarks

- The source writes the dimension `n`, the observed tensor `X`, the planted vector `v_0`, the starting vector `y` and the operator norm `‖Z‖_op`; this note writes $d$, $T$, $v^\star$, $v^0$ and $\lVert Z \rVert_{\mathrm{op}}$.
- The theorem is about the iteration of the source's Section 4.1, started from $v^0 = y/\lVert y\rVert$: the step multiplies the current vector by the observed tensor and renormalizes at every step, and it is not gradient descent on the objective $\langle T, v^{\otimes k}\rangle$ of [[Tensor PCA]] on the sphere.
- The bound is on the loss after a number of iterations that does not depend on the dimension, and the loss it gives is of order $\mu_k/\beta$ at the threshold it asks for; the source's Section 4.1 compares it with what a random initialization can supply.
- The theorem needs the initial correlation as a condition and gives no procedure that produces it: the source writes that "we cannot assume that an initialization satisfying the conditions of Theorem 6" and that, unlike for ordinary matrix factorization, power iteration is "not a practical solution to the tensor principal component problem" (Section 4.1). What a random initialization supplies is what [[A uniform initialization of tensor power iteration needs a growing signal-to-noise ratio]] says.
- The source's message passing algorithm obeys a sharper recursion in the limit of large dimension (Proposition 5.1 of the source), and [[Approximate message passing reaches a small loss if and only if its initial correlation exceeds the threshold its state evolution computes]] is the counterpart of this theorem for it; its proof is deferred by the source to a later publication.
