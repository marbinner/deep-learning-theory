---
type: result
summary: The denoiser that minimizes the expected squared error at a noise level gives, scaled by the noise variance, the score of the data perturbed by Gaussian noise of that level.
rigor: proved
kind: proposition
provenance: published
source: "[[karras2022elucidating]]"
locator: "Section 2, Eq. 1"
assumes: ["[[Exact minimizer of the training objective]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
shows: []
quantity: ["[[Score (definition)]]"]
uses: ["[[Denoiser]]", "[[Score (definition)]]"]
models: []
architectures: ["[[Diffusion models]]"]
review: draft
---

For a data distribution $q_{\mathrm{data}}$ and a noise level $\sigma_\star$, let $q(u; \sigma_\star)$ be the distribution of the data perturbed by Gaussian noise of standard deviation $\sigma_\star$, and let $D$ be the [[Denoiser]] at that level: the function of $u$ that minimizes the expected squared error between its output and the clean signal over clean signals drawn from $q_{\mathrm{data}}$ and Gaussian noise of standard deviation $\sigma_\star$. Under the condition that $D$ is the [[Exact minimizer of the training objective|exact minimizer]] of that expected error, the [[Score (definition)|score]] of $q(u; \sigma_\star)$ is the difference between the denoiser's output and its input, scaled by the noise variance,

$$\nabla_u \log q(u; \sigma_\star) = \bigl(D(u; \sigma_\star) - u\bigr) / \sigma_\star^2 .$$

The identity holds at every noise level and for every data distribution: it is an algebraic consequence of the form of the Gaussian perturbation, and it does not depend on the architecture of the denoiser, on the initialization or on the sampling algorithm. It is the reason a denoiser trained at every noise level gives the score of every marginal of the [[Forward diffusion process]], and the reason the three parameterizations of the learned object — the denoiser, the noise predictor and the score — are interchangeable ([[karras2022elucidating]], Section 2).

```quote
Specifically, if $D(\boldsymbol{x};\sigma)$ is a denoiser function that minimizes the expected $L_{2}$ denoising error for samples drawn from $p_{\text{data}}$ separately for every $\sigma$, [...] where $\boldsymbol{y}$ is a training image and $\boldsymbol{n}$ is noise. [...] The key observation in diffusion models is that $D(\boldsymbol{x};\sigma)$ can be implemented as a neural network $D_{\theta}(\boldsymbol{x};\sigma)$ trained according to Eq. .
```

## Proof

The source states the identity in Section 2 and attributes it to the score-matching literature; it is the same statement as the optimal denoiser of the denoising score matching objective of [[song2019generative]] (Eq. 2). The derivation is a differentiation under the integral of the Gaussian perturbation: the score of the perturbed density is the expected noise given the perturbed input, which is the difference between the input and the denoiser's output, divided by the noise variance.

## Remarks

The identity says what the optimal denoiser gives, not what a trained one gives: a denoiser trained on a finite sample and a finite number of steps approximates the right-hand side, and the gap is the subject of the planned page [[Sampling guarantees for diffusion models]]. It also says nothing about the training objective's weighting over noise levels, which [[karras2022elucidating]] show matters for what the model learns in practice (Section 5).