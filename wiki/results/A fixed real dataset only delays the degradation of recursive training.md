---
type: result
summary: "A StyleGAN2 on FFHQ trained in a synthetic augmentation loop — a fixed real dataset plus a growing pool of synthetic data — still loses quality and diversity over generations: keeping real data only slows the degradation."
rigor: empirical
provenance: published
source: "[[alemohammad2024self]]"
locator: "Sections 4.1 and 4.2"
unreported: [initialization, objective]
architectures: ["[[Diffusion models]]", "[[Generative adversarial networks]]"]
shows: ["[[Model collapse (definition)]]"]
uses: ["[[Recursive training on generated data]]"]
about: "[[Model collapse]]"
review: draft
---

Keeping a fixed real dataset alongside the synthetic data does not prevent the degradation of the fully synthetic loop, it only slows it. In the synthetic augmentation loop, an unconditional StyleGAN2 on $128 \times 128$ FFHQ images is trained at every generation on the full real FFHQ dataset (70,000 images) plus a synthetic pool of all the images the previous generations produced, growing linearly with the generation; the synthetic samples are produced with no sampling bias. Over generations the FID still increases, and the precision and the recall of the synthetic samples still decrease, with the same symptoms as the fully synthetic loop and the same cross-hatching artifacts appearing with less prevalence. A conditional MNIST diffusion model in the same loop, with 60,000 real and 60,000 synthetic samples per generation, shows the same: even with sampling bias the FID increases over generations.

```quote
Figure 8 shows how keeping the full FFHQ dataset in a StyleGAN synthetic augmentation loop still produces the same symptoms as the fully synthetic loop: the overall distance from the real dataset (FID) increases, while the quality (precision) and diversity (recall) of synthetic samples still decrease in the absence of sampling bias.
```

## Method

The synthetic augmentation loop of [[alemohammad2024self]]: the first generation is trained on fully real data; every later generation is trained on the fixed real dataset plus all synthetic samples produced by every previous generation, sampled with a sampling bias $\lambda$. Two setups: a conditional MNIST DDPM (500 steps) with 60,000 real and 60,000 synthetic samples at every generation, and an unconditional StyleGAN2 on FFHQ-128×128 with a real set of 70,000 and a synthetic pool that grows linearly with the generation. FID, precision and recall are measured per generation, as in the fully synthetic loop.

## Remarks

- The finding is that a fixed real dataset is not enough: the degradation of the fully synthetic loop returns, more slowly. The source's fresh data loop, with fresh real samples drawn at every generation, is the variant in which the degradation does not return.
- The growing synthetic pool is the source's model of what happens to a domain of data, such as the internet, in a fresh data loop with almost no newly sampled data points and unlimited access to previous generations' samples.
- The measurements are distributional (FID, precision, recall); no downstream task is trained on the generated data.
