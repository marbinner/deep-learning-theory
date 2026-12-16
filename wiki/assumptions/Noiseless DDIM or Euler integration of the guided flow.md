---
type: assumption
summary: The guided reverse flow is integrated with noiseless DDIM or Euler steps, to match the continuous flow being analyzed.
axis: algorithm
source: "[[pfrommer2026understanding]]"
locator: "Section 4"
review: draft
---

The image experiments integrate the guided flow with either noiseless DDIM steps or Euler integration, with no stochastic noise added during sampling.

```quote
We conduct an empirical investigation into the behavior of latent image diffusion models in both text- and class-conditioned as well as different latent spaces.
We use Stable Diffusion 1.5 and FLUX-Klein-9B for text-conditioned experiments and DiT models we trained with velocity prediction for class-conditional experiments on ImageNet.
We use either noiseless DDIM or Euler-integration configurations to match the flow-based sampling ODE we analyze.
```
