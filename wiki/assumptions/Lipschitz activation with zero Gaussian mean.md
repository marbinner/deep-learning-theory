---
type: assumption
summary: The scalar activation of the random features layer is Lipschitz and has zero expectation at a Gaussian argument of the variance of the pre-activations.
axis: architecture
source: "[[schroder2023deterministic]]"
locator: "Assumption A.9"
models: ["[[Random features model]]"]
review: draft
---

The scalar activation $\varphi$ applied entrywise to the pre-activations is Lipschitz with a finite constant $C_\varphi$, and for a Gaussian random variable $\xi \sim \mathcal{N}(0, r_1)$ it satisfies $\mathbb{E}[\varphi(\xi)] = 0$.

```quote
The scalar function $\sigma_{1}$ is $\lambda_{\sigma}$-Lipschitz and satisfies $\langle{\sigma_{1}}\rangle_{\mathcal{N}(r_{1})}=0$, where

$$\langle{f}\rangle_{\mathcal{N}(\sigma^{2})}:=\frac{1}{\sqrt{2\pi}\sigma}\int_{\mathbb{R}}f(x)\exp\Bigl(-\frac{x^{2}}{2\sigma^{2}}\Bigr)\operatorname{d}\!{}x.$$

(70)
```

> [!notation]
> - $C_\varphi$ — the Lipschitz constant of the activation; the source writes it $\lambda_\sigma$.
> - $\xi$ — a Gaussian random variable with mean zero and variance $r_1$.
> - $r_1$ — the variance of the pre-activations, from the concentrated Gram assumption.

## Remarks

- The source writes the activation as $\sigma_1$ and its Lipschitz constant as $\lambda_\sigma$; this note writes the wiki's symbol $\varphi$ for the activation and $C_\varphi$ for the constant to avoid the wiki's $\lambda$ for a ridge penalty.
- The condition says the activation is centered in the Gaussian measure of the pre-activations, which is the measure the averaging is taken over in the source's notation for the Gaussian expectation.
