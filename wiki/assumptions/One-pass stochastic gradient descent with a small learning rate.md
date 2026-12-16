---
type: assumption
summary: "The linear VAE is trained by one pass of stochastic gradient descent, with each example used once and a common learning rate in the small-rate limit."
axis: algorithm
source: "[[ichikawa2023learning]]"
locator: "Section 3 and Section 5.2"
review: draft
---

The linear VAE is trained by one pass of stochastic gradient descent over examples drawn from the data model: each example is used once, and at every step the encoder, decoder and variance parameters are updated by the gradients of the per-example objective with a common learning rate. The analysis takes the limit in which that common learning rate is small.

```quote
We consider a standard training algorithm using the stochastic gradient descent to solve the optimization problem defined in Eq. (7). To simplify the theoretical analysis, we assume a one-pass setting, where each data sample ${\bm{x}}^{\mu}$ is used only once. At $t$ steps, the model parameters $W^{t}$, $V^{t}$ and $D^{t}$ are updated using a new sample ${\bm{x}}^{t}$ according to the following: [...] To further reduce the degrees of freedom of the ODEs, we assume that the regularization parameter $\lambda=0$ and a common learning rate $\tau=\tau_{W}=\eta_{V}=\tau_{D}$.
```

> [!notation]
> - $\tau$ — the common learning rate for the encoder, decoder and variance parameters; the source writes it `\tau` (and `\eta_V` for the decoder-variance rate in Section 5.2).

## Remarks

The source's theorem for the model-matched fixed point also sets the L2 penalty parameter to zero; see [[The evidence lower bound is weighted by beta]]. The source notes that the analysis extends to finite mini-batch SGD (Section 3).
