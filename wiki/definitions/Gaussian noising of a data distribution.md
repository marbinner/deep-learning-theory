---
type: definition
kind: object
axis: [data, target]
summary: The forward process that replaces a clean input by a scaled copy plus Gaussian noise at every noise level, and the target that a denoiser regresses there.
source: "[[latourellevigeant2026generalization]]"
locator: "Section 1, Eqs. (2) and (4)"
review: draft
---

**Gaussian noising of a data distribution** is the forward process of a diffusion model at a noise level: a clean input $x$ drawn from the data distribution is replaced by a scaled copy of it plus Gaussian noise of standard deviation $\sigma$, and the denoising target at that level is the negative of the noise that was added, which is what the denoiser is fitted to. Equivalently, the target is the conditional mean of the clean input given the noisy one, up to the scaling and the sign that the parameterization fixes, and the score of the noisy distribution is recovered from the denoiser and $\sigma$.

```quote
This process progressively transforms the data distribution into Gaussian noise. Its marginal distribution ${\bm{x}}_{t}\sim\pi_{t}$ admits the explicit representation [...] Simulating (3) requires estimating the score $\nabla\log\pi_{t}$ at every noise level $t$ from the training samples ${({\bm{x}}_{0,i})}_{i\leq n}$. By Tweedie’s formula, this can be accomplished by writing the score estimator as $\widehat{\bm{S}}_{t}:=\widehat{\bm{f}}_{t}/\sigma_{t}$ and fitting the denoiser $\widehat{\bm{f}}_{t}$ over a model class ${\mathcal{F}}_{d}$ by minimizing the empirical denoising score matching (DSM) objective [54, 94]:

$$\widehat{\bm{f}}_{t}=\argmin_{\bm{f}\in{\mathcal{F}}_{d}}\frac{1}{dn}\sum_{i=1}^{n}\mathbb{E}_{{\bm{z}}\sim\mathcal{N}(0,\mathbf{I}_{d})}\left[\bigl\|\bm{f}(\rho_{t}{\bm{x}}_{0,i}+\sigma_{t}{\bm{z}})+{\bm{z}}\bigr\|_{2}^{2}\right].$$

(4)
```

## Remarks

- The noising process fixes both the data distribution and the target: the distribution of the clean inputs is the data, and the conditional mean at each noise level is determined by it and by the Gaussian noise.
- The source states the forward process as an Ornstein–Uhlenbeck process, whose marginals are the scaled copy plus Gaussian noise above; [[Denoising score matching]] states the same objective in the clean-image parameterization, and the two differ only by the sign and the scaling.
- The wiki's $t$ is the training time, so the notes that use this definition do not use a letter for the noise level.
