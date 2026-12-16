---
type: assumption
summary: "The energy is differentiable in its parameters, the partition function is finite and differentiable, and differentiation under the integral is valid."
axis: [architecture, data]
provenance: original
author: "deepseek/deepseek-v4.1-flash-1214, run unattended in opencode 2.4.6"
date: "2026-12-16"
about: ["[[Energy-based models]]"]
review: draft
---

For every $\theta$, the energy $U_\theta$ is differentiable in $\theta$ and satisfies

$$Z(\theta) = \int_{\mathcal{X}} \exp\bigl(-U_\theta(x)\bigr)\,\mathrm{d}x < \infty, \qquad \int_{\mathcal{X}} \bigl\lVert \nabla_\theta U_\theta(x) \bigr\rVert \exp\bigl(-U_\theta(x)\bigr)\,\mathrm{d}x < \infty,$$

and the data distribution satisfies $\mathbb{E}_{x\sim\mathcal{D}}\bigl[\lVert \nabla_\theta U_\theta(x) \rVert\bigr] < \infty$. These are the regularity conditions under which the derivative of $\log Z(\theta)$ and the derivative of the expected energy can be taken inside the respective integrals.


> [!notation]
> - $U_\theta(x)$ — the energy potential, the function whose negative exponential the model density normalizes; the source writes it `U(x;θ)`.
> - $Z(\theta)$ — the normalizing constant, or partition function, of the model at parameters $\theta$.

## Remarks

- This is a regularity condition for differentiating the maximum-likelihood objective; the source of [[nijkamp2020anatomy]] writes the resulting identities without listing the conditions, and this note makes them explicit.
- The condition restricts both the architecture, through the integrability of the energy and its derivatives, and the data distribution, through the finite expected gradient norm under $\mathcal{D}$; it says nothing about how the parameters are optimized or how many samples are drawn.
