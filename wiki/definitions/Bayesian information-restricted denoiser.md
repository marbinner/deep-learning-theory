---
type: definition
kind: object
aliases: [BIRD model, Bayesian information restricted diffusion model]
summary: A denoiser computed from the training set, in which each pixel is the posterior mean over the training images given only a restricted observation of the noisy image, such as a patch.
axis: [architecture, objective, algorithm]
source: "[[hunt2026exact]]"
locator: "Section 2.1, Eq. (3)"
architectures: ["[[Diffusion models]]"]
review: draft
---

Let $x_1, \dots, x_n$ be the training images and let $\zeta_j$ be the **restricted observation** of pixel $j$ at a noise level: a function, possibly random, of the noised image. For example, $\zeta_j$ is the patch of noisy pixels around pixel $j$. The **Bayesian information-restricted denoiser** estimates the clean value of pixel $j$ by

$$\hat D_j(\zeta_j) = \sum_{i=1}^n x_{i j}\, \hat\pi_i(\zeta_j), \qquad \hat\pi_i(\zeta_j) = \frac{\mathbb{P}(\zeta_j \mid x_i)}{\sum_{k=1}^n \mathbb{P}(\zeta_j \mid x_k)} .$$

The weight $\hat\pi_i$ is the posterior probability that the observation came from the training image $x_i$. The denoiser is computed from the training set and has no trained parameters.

```quote
In the BIRD framework, the pixel $x$ then estimates the denoised pixel value $M_{x,t}[\mathcal{C}_{x,t}]$ by using only the information contained in its local observation. The optimal Bayesian MMSE individual pixel denoiser has a structure similar to that of $M_{t}$ in (2):
```

> [!notation]
> - $\zeta_j$ — the restricted observation of pixel $j$: what this pixel may see of the noised image.
> - $\hat D_j$ — the estimate of the clean value of pixel $j$, a function of its restricted observation.
> - $\hat\pi_i$ — the posterior weight of the training image $x_i$, given the restricted observation.

## Remarks

- If every pixel sees the whole noised image, this is the optimal denoiser of the empirical distribution, which reproduces the training set ([[The optimal denoising score reproduces the training set]]).
- The source defines memorization for such a denoiser as the collapse of the weights $\hat\pi$ onto one training image. It speaks of consistent generalization when they do not collapse and the denoiser is close to the one computed from infinitely many images.
- The source writes the noised image `\phi_t`, the clean image `\varphi`, the pixel `x` and the observation `\mathcal{C}_{x,t}`.
- With patches the model was studied before under the name local score model; the source refers to that work in Section 2.1.
