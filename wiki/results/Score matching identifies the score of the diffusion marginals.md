---
type: result
summary: With enough data and capacity, the optimum of the continuous denoising score matching objective equals the score of the marginals of the forward diffusion process.
rigor: proved
kind: proposition
provenance: published
source: "[[song2021score]]"
locator: "Section 4, Eq. (7)"
assumes: []
independent-of: [target, architecture, initialization, objective, algorithm, regime]
shows: []
quantity: ["[[Score (definition)]]"]
uses: ["[[Forward diffusion process]]", "[[Score (definition)]]", "[[Denoiser]]"]
models: []
architectures: ["[[Diffusion models]]"]
review: draft
---

For a [[Forward diffusion process]] $\{u_\tau\}_{\tau \in [0, T]}$ with marginals $q_\tau$, the continuous denoising score matching objective is the expected squared error between a score network $\hat{s}(u, \tau)$ and the score of the transition kernel from the data, integrated over time and over the data. [[song2021score]] state that with sufficient data and model capacity, the optimum of this objective equals the score $\nabla_u \log q_\tau(u)$ of the marginals for almost all $u$ and $\tau$. The objective uses the transition kernel $q(u_\tau \mid u_0)$, which is a Gaussian in closed form when the forward drift is affine, as for the VP and VE SDEs ([[song2021score]], Section 4).

The statement is conditional on sufficient data and capacity: it is the population-level identification of the optimum, not a finite-sample or finite-capacity guarantee. The paper gives no rate and no theorem beyond the cited consistency of score matching; the condition is the same as for score matching in general ([[song2019generative]], Section 2). What the trained network gives at a finite sample is the subject of the planned page [[Sampling guarantees for diffusion models]].

```quote
With sufficient data and model capacity, score matching ensures that the optimal solution to Eq. 7, denoted by $\mathbf{s}_{{\boldsymbol{\theta}}^{\ast}}(\mathbf{x},t)$, equals $\nabla_{\mathbf{x}}\log p_{t}(\mathbf{x})$ for almost all $\mathbf{x}$ and $t$. [...] We typically need to know the transition kernel $p_{0t}(\mathbf{x}(t)\mid\mathbf{x}(0))$ to efficiently solve Eq. 7. When $\mathbf{f}(\cdot,t)$ is affine, the transition kernel is always a Gaussian distribution, where the mean and variance are often known in closed-forms and can be obtained with standard techniques.
```

## Proof

The source states the result in Section 4 and attributes the consistency to the score-matching literature (Hyvärinen 2005; the consistency results cited in [[song2019generative]]). The derivation differentiates the Gaussian transition kernel under the integral and identifies the minimizer of the weighted squared error as the score of the marginal, the same computation as the denoiser-score identity of [[The optimal denoiser gives the score of the noise-perturbed data]].

## Remarks

- The objective is an integral over all noise levels, so the trained network gives the score at every $\tau$, which is what the reverse-time SDE and the [[Probability flow ODE]] need at every step.
- The choice of the weighting function $\lambda$ changes the relative weight of the noise levels but not the identification of the optimum; [[karras2022elucidating]] show the choice matters for what the model learns in practice (Section 5).