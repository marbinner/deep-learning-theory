---
type: definition
kind: object
aliases: [Denoising network, Denoising function]
summary: The network that predicts the clean signal from a noisy input at a given noise level; its difference from the input, scaled by the noise variance, is the score of the noise-perturbed data distribution.
axis: [architecture]
source: "[[karras2022elucidating]]"
locator: "Section 2"
review: draft
---

The **denoiser** of a [[Diffusion models|diffusion model]] at noise level $\sigma_\star$ is the function $D(u; \sigma_\star)$ that minimizes the expected squared error between its output and the clean signal over clean signals $v$ drawn from the data distribution and Gaussian noise $\xi$ of standard deviation $\sigma_\star$:

$$D(u; \sigma_\star) = \arg\min_{D'} \mathbb{E}_{v \sim q_{\mathrm{data}}}\, \mathbb{E}_{\xi \sim \mathcal{N}(0, \sigma_\star^2 I)} \lVert D'(v + \xi; \sigma_\star) - v \rVert_2^2 .$$

The score of the noise-perturbed data distribution is the difference between the denoiser's output and its input, scaled by the noise variance,

$$\nabla_u \log q(u; \sigma_\star) = \bigl(D(u; \sigma_\star) - u\bigr) / \sigma_\star^2,$$

so a denoiser trained at every noise level gives the score of every marginal of the [[Forward diffusion process]] ([[karras2022elucidating]], Section 2). In practice $D$ is a neural network $D_\theta$, trained by minimizing the same error over a distribution of noise levels; [[karras2022elucidating]] represent it with a $\sigma_\star$-dependent skip connection,

$$D_\theta(u; \sigma_\star) = k_{\mathrm{skip}}(\sigma_\star)\, u + k_{\mathrm{out}}(\sigma_\star)\, F_\theta\bigl(k_{\mathrm{in}}(\sigma_\star)\, u;\, k_{\mathrm{noise}}(\sigma_\star)\bigr),$$

with $F_\theta$ the raw network and $k_{\mathrm{skip}}, k_{\mathrm{in}}, k_{\mathrm{out}}, k_{\mathrm{noise}}$ preconditioning functions chosen so that the network's inputs and targets have unit variance and its errors are amplified as little as possible (Section 5, Eq. 11).

> [!notation]
> - $D$ — the denoiser: the function that predicts the clean signal from a noisy input at noise level $\sigma_\star$, implemented as the neural network $D_\theta$.
> - $F_\theta$ — the raw neural network layers from which $D_\theta$ is derived by the preconditioning.
> - $v$ — a clean signal drawn from the data distribution. The source writes `$\boldsymbol{y}$`.
> - $\xi$ — the Gaussian noise of standard deviation $\sigma_\star$ added to a clean signal.
> - $q_{\mathrm{data}}$ — the data distribution: the distribution of the clean signals.
> - $\sigma_\star$ — the noise level: the standard deviation of the added Gaussian noise. The source writes `$\sigma$`, which this wiki reserves for the label noise, so this note writes $\sigma_\star$.
> - $k_{\mathrm{skip}}, k_{\mathrm{in}}, k_{\mathrm{out}}, k_{\mathrm{noise}}$ — the preconditioning functions of the denoiser: skip scaling, input and output scaling, and the noise-level conditioning input.

```quote
Specifically, if $D(\boldsymbol{x};\sigma)$ is a denoiser function that minimizes the expected $L_{2}$ denoising error for samples drawn from $p_{\text{data}}$ separately for every $\sigma$, [...] where $\boldsymbol{y}$ is a training image and $\boldsymbol{n}$ is noise. In this light, the score function isolates the noise component from the signal in $\boldsymbol{x}$, and Eq. 1 amplifies (or diminishes) it over time. [...] The key observation in diffusion models is that $D(\boldsymbol{x};\sigma)$ can be implemented as a neural network $D_{\theta}(\boldsymbol{x};\sigma)$ trained according to Eq. .
```

## Remarks

- The source writes the data distribution as `$p_{\text{data}}$` and the perturbed distribution as `$p(\boldsymbol{x};\sigma)$`, the clean signal as `$\boldsymbol{y}$`, the input as `$\boldsymbol{x}$` and the noise as `$\boldsymbol{n}$`; here they are $q_{\mathrm{data}}$, $q(u; \sigma_\star)$, $v$, $u$ and $\xi$. The source writes its preconditioning functions `$c_{\text{skip}}$` and so on; this note names them $k_{\mathrm{skip}}$ and so on, because `$c$` is the normalization constant of [[Score (definition)]]. The identity between the denoiser and the score, $\nabla_u \log q(u; \sigma_\star) = (D(u; \sigma_\star) - u)/\sigma_\star^2$, is the same statement as the denoising score matching objective of [[song2019generative]] (Eq. 2): the optimal denoiser at noise level $\sigma_\star$ gives the score of $q(\cdot; \sigma_\star)$ almost surely.
- The denoiser and the score network are two parameterizations of the same learned object. In [[ho2020denoising]] the noise-prediction network predicts the noise $\xi$ itself, and the denoiser is recovered from it up to the schedule; in [[song2019generative]] the score network predicts the score directly. [[karras2022elucidating]] show that the three parameterizations are related by the preconditioning functions and that the choice matters mainly for training robustness, not for what the model can express.
- The denoiser at noise level $\sigma_\star$ approaches the dataset mean as $\sigma_\star \to \infty$ ([[karras2022elucidating]], Figure 1b): at high noise the best prediction of the clean signal is the average signal, and the score points towards the data mean.
- The denoiser is the object that the sampling of a diffusion model is built from: every sampler of [[karras2022elucidating]] and [[song2021score]] evaluates the denoiser or the score network at a sequence of noise levels, and the number of evaluations, the neural function evaluations, is the cost of sampling.