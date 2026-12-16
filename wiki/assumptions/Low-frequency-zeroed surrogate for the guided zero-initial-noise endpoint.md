---
type: assumption
summary: For the mode-share experiment, the guided zero-initial-noise endpoint is replaced by the endpoint from a standard Gaussian initial latent with its lowest 75% of 2D DCT frequencies along each spatial axis set to zero.
axis: initialization
source: "[[pfrommer2026understanding]]"
locator: "Section 4; Appendix D"
review: draft
---

In the Figure 8 mode-share experiment the source does not evaluate the true zero-initial-noise endpoint directly, because it finds that with certain prompts and models $x_1=0$ produces highly artifacted images as an out-of-distribution initial state. Instead it starts the sampler from a low-frequency-zeroed initial latent: a draw $u_1\sim\mathcal{N}(0,I)$ with the lowest $75\%$ of its two-dimensional DCT frequencies along each spatial axis set to zero in every latent channel. The endpoint reached from this latent is the surrogate for the guided zero-initial-noise endpoint, and the mode it exhibits is taken from eight such low-frequency-zeroed samples at guidance strength $12$, assigned only when all eight are labelled confidently and identically.

```quote
For our experiments, we approximate $\bar{\mu}$ by the average over $\gamma=0$ samples (i.e. $\bar{\mu}\approx\mathbb{E}_{p_{\gamma=0}(x)}[x]$). For $y_{\gamma,0}(0)$, we find that, with certain prompts and models, evaluating $y_{\gamma,0}(0)$ directly produces highly artifacted images, as $x_{1}=0$ is out of distribution. As a more stable alternative we instead start the sampler from a low-frequency-zeroed $x_{1}$: a draw $x_{1}\sim\mathcal{N}(0,I)$ with the lowest $75\%$ of its 2D DCT frequencies along each spatial axis set to zero in every latent channel. This removes the coarse structure of $x_{1}$, which determines the global layout of the sample, while keeping the high-frequency statistics of the latent in-distribution for the model. This avoids most of the artifacts of $x_{1}=0$ while retaining the essential structure (see Figure 10).

[...]

The mode exhibited by $y_{\gamma,0}(0)$ is taken from 8 low-frequency-zeroed samples at $\gamma=12$, and is assigned only when all 8 are labeled confidently and identically; otherwise the prompt has no predicted mode.
```

> [!notation]
> - $u$ — a state in the data space at diffusion time $\tau$; $u_1$ is the initial latent at diffusion time $1$. The source writes `$x_1$`.
> - $\tau$ — the diffusion time, from data at $0$ to noise at $1$. The source writes `$t$`.
> - $\gamma$ — the classifier-free guidance strength.
