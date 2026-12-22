---
type: definition
kind: object
summary: The affine map that minimizes the denoising loss over a fixed training set with infinitely many noise draws; it depends on the training set only through its mean and covariance.
axis: [architecture, objective, algorithm]
source: "[[wang2026random]]"
locator: "Section 2, Eqs. (1) and (2)"
uses: ["[[Denoising score matching]]"]
architectures: ["[[Diffusion models]]"]
review: draft
---

Let $x_1, \dots, x_n$ be the training inputs, with mean $\hat\mu$ and covariance $\hat\Sigma$. At each noise level $\sigma$ take a denoiser that is an affine function of the noised input $z = x + \sigma \varepsilon$. The **optimal linear denoiser of the training set** is the minimizer of the [[denoising score matching]] loss over the training set, with the noise averaged exactly:

$$\hat D(z; \sigma) = \hat\mu + \hat\Sigma (\hat\Sigma + \sigma^2 I)^{-1} (z - \hat\mu) .$$

The training set enters only through its first two moments. The reverse process that this denoiser drives, without added noise, can be solved in closed form. It maps the initial noise to a sample by an affine map.

```quote
As in linear regression, the training data enters the learned denoiser only through their first two moments (Hastie et al., 2022). More explicitly, minimizing DSM $\mathcal{L}_{\sigma}$ for the empirical dataset [...] yields the optimal empirical linear denoiser, depending on $\hat{\bm{\mu}},\hat{\bm{\Sigma}}$.
```

> [!notation]
> - $\hat D$ — the optimal linear denoiser of the training set.
> - $\hat\mu$ — the mean of the training inputs.
> - $\hat\Sigma$ — the covariance of the training inputs.
> - $z$ — a noised input, $z = x + \sigma \varepsilon$.
> - $\varepsilon$ — a standard Gaussian noise vector.

## Remarks

- It is the denoiser of a Gaussian distribution with the mean and covariance of the training set, so the reverse process generates samples from that Gaussian.
- It cannot reproduce single training examples, whatever the noise level. This separates it from the minimizer over all functions, which does ([[The optimal denoising score reproduces the training set]]).
- The source writes the noised input `\mathbf{x}` and the denoiser `\mathbf{D}_{\hat{\bm{\Sigma}}}^{*}`.
