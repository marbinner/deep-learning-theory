---
type: result
summary: "On the 2D ring of eight Gaussians and the 2D grid of 25, the baseline GAN misses modes; packing two or more samples into the discriminator recovers substantially more modes with the same generator."
rigor: empirical
provenance: published
source: "[[lin2018pacgan]]"
locator: "Section 3.1, Table 1"
assumes: ["[[Generative adversarial network (definition)]]", "[[Eight Gaussians on a circle]]", "[[Twenty-five Gaussians on a grid]]", "[[Adam]]", "[[Logistic GAN losses]]"]
shows: ["[[Mode collapse]]"]
unreported: [target, initialization]
about: ["[[Mode collapse]]", "[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

> [!notation]
> - $r$ — the packing factor, the number of samples the discriminator takes jointly; the source writes it `m`.

Train a baseline [[Generative adversarial network (definition)|GAN]] and PacGAN on the [[Eight Gaussians on a circle|2D ring of eight Gaussians]] and the [[Twenty-five Gaussians on a grid|2D grid of 25 Gaussians]], with the same generator and training recipe and only the discriminator changed to take $r$ samples jointly. Table 1 of [[lin2018pacgan]] reports that the baseline GAN recovers $6.3\pm0.5$ of the $8$ modes on the ring and $17.3\pm0.8$ of the $25$ modes on the grid, averaged over 10 trials. With packing factor $r=2$, PacGAN recovers $7.9\pm0.1$ modes on the ring and $23.8\pm0.7$ on the grid; with $r=3$ and $r=4$ it recovers $7.8\pm0.1$ modes on the ring and $24.6\pm0.4$, $24.8\pm0.2$ modes on the grid. On the grid, increasing $r$ increases the average number of recovered modes; on the ring, $r=2$ already recovers almost all modes. The source also reports that the fraction of high-quality samples is comparable for the baseline and PacGAN, so the improvement is in coverage rather than in individual sample quality.

```quote
2D-ring

2D-grid

Modes
high quality
reverse KL

Modes
high quality
reverse KL

(Max 8)
samples

(Max 25)
samples

GAN [19]
6.3$\pm$0.5
98.2$\pm$0.2 %
0.45$\pm$0.09

17.3$\pm$0.8
94.8$\pm$0.7 %
0.70$\pm$0.07

[...]

PacGAN2 (ours)
7.9$\pm$0.1
95.6$\pm$2.0 %
0.07$\pm$0.03

23.8$\pm$0.7
91.3$\pm$0.8 %
0.13$\pm$0.04

PacGAN3 (ours)
7.8$\pm$0.1
97.7$\pm$0.3 %
0.10$\pm$0.02

24.6$\pm$0.4
94.2$\pm$0.4 %
0.06$\pm$0.02

PacGAN4 (ours)
7.8$\pm$0.1
95.9$\pm$1.4 %
0.07$\pm$0.02

24.8$\pm$0.2
93.6$\pm$0.6 %
0.04$\pm$0.01

[...]

Table 1: Two measures of mode collapse proposed in [63]
for two synthetic mixtures of Gaussians: number of modes captured by the generator and percentage of high quality samples, as well as reverse KL.
```

## Method

The 2D ring and 2D grid are the mixtures of [[Eight Gaussians on a circle|eight Gaussians on the unit circle]] and [[Twenty-five Gaussians on a grid|25 Gaussians on a regular grid]] defined in Section 3 of [[lin2018pacgan]]. All compared models share a generator with four hidden layers of 400 units, ReLU activations and batch normalization, taking a two-dimensional spherical Gaussian latent with zero mean and unit variance. The discriminator has three hidden layers of 200 units with LinearMaxout of five pieces and no batch normalization, except that a packed discriminator takes $r$ samples as input; ALI additionally has an encoder used only for evaluation. The source trains with Adam, updating generator and discriminator once per mini-batch of 100, for 100,000 samples and 400 epochs. The discriminator's loss is $\log(1+\exp(-D(\text{real data})))+\log(1+\exp(D(\text{generated data})))$ and the generator's loss is $\log(1+\exp(D(\text{real data})))+\log(1+\exp(-D(\text{generated data})))$ ([[Logistic GAN losses]]). It evaluates 2,500 generated samples per trial and averages each metric over 10 trials with standard error. A mode is counted as recovered if at least one generated sample lies within three standard deviations of its centre; reverse Kullback–Leibler divergence is computed by assigning each generated sample to its closest mode and comparing the induced mode distribution with the real one. The source does not report the initialization of the networks or the seed.

## Remarks

- The comparison isolates the effect of packing because the generator and loss are unchanged and only the discriminator's input changes; the source's Section 3.1.1 varies the discriminator's hidden width from 50 to 250 nodes and reports no significant improvement of the metrics with parameter count, suggesting the gain is not from extra parameters.
- The baseline recipe is one fixed GAN implementation, and the source reports that minibatch discrimination is sensitive to the dataset; the finding is about these synthetic mixtures, where the true modes are known.
- The theoretical part of the source analyzes how packing changes the total variation between product distributions for a mode-collapsing pair, giving a reason that a packed discriminator penalizes missing modes (Section 4.2); the experiment is a separate observation on training.
