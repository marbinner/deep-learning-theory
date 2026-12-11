---
type: result
summary: "In the fully synthetic loop, a conditional MNIST diffusion model and a StyleGAN2 on FFHQ trained generation after generation on their own synthetic outputs lose quality and diversity: FID grows, precision and recall fall."
rigor: empirical
provenance: published
source: "[[alemohammad2024self]]"
locator: "Sections 3.2, 3.3 and 3.4"
unreported: [initialization, objective]
architectures: ["[[Diffusion models]]", "[[Generative adversarial networks]]"]
shows: ["[[Model collapse (definition)]]"]
uses: ["[[Recursive training on generated data]]"]
about: "[[Model collapse]]"
review: draft
---

In the fully synthetic loop, generative models trained exclusively on the synthetic data of the previous generation lose both the quality and the diversity of their outputs. A conditional diffusion model with 500 steps trained on MNIST, and an unconditional StyleGAN2 trained on $128 \times 128$ FFHQ images, each trained on 60,000 (resp. 70,000) synthetic samples from the generation before, show a Fréchet Inception Distance that grows over generations while precision and recall fall, until the synthetic distribution has little resemblance to the real one. Without sampling bias the modes of the synthetic data drift from the real ones and merge, and by generation 10 the MNIST samples are almost illegible; with a sampling bias of 0.8 the movement of the modes is confined within the support of the real data and their variance decreases rapidly, the samples remain legible, precision can rise, but recall falls faster and FID still grows.

```quote
In the absence of sampling bias, the distribution of synthetic data undergoes a random walk deviating from the original distribution, caused by the finite sample size of any given training dataset. Consequently, as the generations progress, both the precision and recall of models decrease, while the FID metric exhibits a steady increase. [...] We see that involvement of sampling bias results in increase of precision in generations; however, it causes a faster drop of recall compared to the case without sampling bias, which all together results in an increase in FID, making it a MAD generative process. [...] In the presence of sampling bias, the movement of modes of synthetic data is confined within the support of the real data, unlike the case without sampling bias where the modes merge together. However, the variance of synthetic data rapidly decreases, resulting in very limited diversity within the synthetic data.
```

## Method

Two model families, each in a fully synthetic loop: a conditional DDPM (500 diffusion steps) on MNIST and an unconditional StyleGAN2 on FFHQ-128×128. The first generation is trained on fully real data; every later generation is trained only on 60,000 (MNIST) or 70,000 (FFHQ) synthetic samples from the immediately preceding model, each produced with a sampling bias $\lambda$. FID, precision (quality) and recall (diversity) are measured per generation, with a LeNet feature extractor for MNIST and the Inception network for FFHQ; t-SNE plots of the synthetic data per generation show the modes. The same loops are run with GMMs, WGANs and normalizing flows in the appendix, all degrading.

## Remarks

- The sampling bias $\lambda \le 1$ is the source's own modelling device for how much of the true distribution the synthetic samples cover; the source says it is unlikely that synthetic data is generated without sampling bias in practice.
- The measurements are of distributional distance and of precision and recall, not of a downstream task; the source does not train a classifier on the generated data.
- The source's own framing of the finding is the term Model Autophagy Disorder (MAD): a generative process whose expected distance to the reference distribution increases over generations. The wiki's [[Model collapse (definition)]] is the same process as [[shamailov2023curse]] name it.
