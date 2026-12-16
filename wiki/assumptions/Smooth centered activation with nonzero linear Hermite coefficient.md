---
type: assumption
summary: The activation has bounded first three derivatives, zero mean under the standard normal distribution, and a nonzero covariance with that standard normal.
axis: architecture
source: "[[ba2022highdimensional]]"
locator: "Assumption 1"
review: draft
---

The activation $\varphi$ of the network has bounded first, second and third derivatives on $\mathbb{R}$. Under the standard normal distribution, its mean is zero and its covariance with the random variable is nonzero:

$$\mathbb{E}[\varphi(G)] = 0, \qquad \mathbb{E}[G\,\varphi(G)] \neq 0 .$$

```quote
The nonlinear activation $\sigma$ has $\lambda_{\sigma}$-bounded first three derivatives almost surely. In addition, the activation function satisfies $\mathbb{E}[\sigma(z)]=0$,
$\mathbb{E}[z\sigma(z)]\neq 0$, for $z\sim\mathcal{N}(0,1)$.
```

> [!notation]
> - $G$ — a standard normal random variable.

## Remarks

- The source writes the activation as `\sigma`; this note writes $\varphi$, as the wiki's notation does.
- The source's condition is that the activation has no constant part and a nonzero first Hermite coefficient. Its proof of the Gaussian equivalence theorem additionally requires the activation to be odd ([[ba2022highdimensional]], Theorem 5).
