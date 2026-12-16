---
type: result
summary: For FLUX-Klein-9B prompts split near-evenly between two modes at guidance one, the share of samples in the mode of the low-frequency-zeroed surrogate for the zero-initial-noise endpoint grows with guidance while some diversity remains.
rigor: empirical
provenance: published
source: "[[pfrommer2026understanding]]"
locator: "Section 4, Figure 8"
assumes: ["[[Text prompts with two near-evenly divided modes at guidance one]]", "[[Shared initial Gaussian noise across guidance levels]]", "[[Noiseless DDIM or Euler integration of the guided flow]]", "[[Low-frequency-zeroed surrogate for the guided zero-initial-noise endpoint]]"]
unreported: [target, objective, regime]
architectures: ["[[Diffusion models]]"]
about: ["[[Effect of guidance on diversity]]"]
review: draft
---

On text-conditioned FLUX-Klein-9B, for [[Text prompts with two near-evenly divided modes at guidance one|prompts whose samples split near-evenly between two modes at guidance strength one]], [[Noiseless DDIM or Euler integration of the guided flow|sampling with noiseless DDIM or Euler steps]], [[Shared initial Gaussian noise across guidance levels|the same initial Gaussian noises across guidance levels]], and the [[Low-frequency-zeroed surrogate for the guided zero-initial-noise endpoint|low-frequency-zeroed surrogate for the guided zero-initial-noise endpoint]], the fraction of samples in the mode exhibited by that surrogate increases with guidance strength; the increase is bounded and some samples remain outside that mode at high guidance.

```quote
In Figure 8 we test the predicted direction of mode collapse.
For prompts whose samples split near-evenly between two modes at $\gamma=1$ (e.g. the subject facing left or right, or the color of a flower), the share of samples in the mode exhibited by $y_{\gamma,0}(0)$ grows with $\gamma$.
As predicted by our model, the degree of collapse is also bounded: while the share of $y_{\gamma,0}(0)$ samples increases, even at high $\gamma$, we still retain some diversity.
```

> [!notation]
> - $\gamma$ — the classifier-free guidance strength.

## Method

The source generates samples with FLUX-Klein-9B from text prompts selected to split near-evenly between two modes at guidance strength one and uses 512 initial noises shared across guidance strengths. It does not evaluate the true zero-initial-noise endpoint directly, since it finds that with certain prompts and models the zero initial state is out of distribution and produces highly artifacted images; instead it starts the sampler from a low-frequency-zeroed standard Gaussian latent, whose lowest $75\%$ of two-dimensional DCT frequencies along each spatial axis are set to zero in every latent channel, and uses the resulting endpoint as a surrogate for the guided zero-initial-noise endpoint. It scores each sample's mode with a vision-language model against the mode exhibited by eight low-frequency-zeroed samples at guidance strength $12$, assigned only when all eight are labelled confidently and identically, and reports the share of samples in that mode in Figure 8. The experiment does not control or measure the widths of the two modes, and its prompts and image modes are not synthetic Gaussian mixtures.

