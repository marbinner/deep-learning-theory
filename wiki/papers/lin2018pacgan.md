---
type: paper
title: "PacGAN: The power of two samples in generative adversarial networks"
authors: [Zinan Lin, Ashish Khetan, Giulia Fanti, Sewoong Oh]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1712.04086"
summary: Proposes packing several samples into one discriminator input to penalize mode collapse, defines a formal mode-collapse region, and reports improved mode coverage on synthetic mixtures, stacked MNIST and CelebA.
review: draft
---

> [!notation]
> - $r$ — the packing factor, the number of samples the discriminator takes jointly; the source writes it `m`.
> - $\mathcal{G}$ — the distribution of the generator's samples.
> - $A$ — the set on which the target has large mass and the generator small mass.
> - $\varepsilon$ — an upper bound on the generator's mass on $A$.
> - $\delta$ — a lower bound on the target's mass on $A$.

## What it shows

- **Packing.** The discriminator can be changed to take $r$ samples jointly, all real or all generated, while the generator and its loss stay unchanged; the source calls this *packing* and the degree $r$ the packing factor (Section 2). It argues that packing penalizes a generator that drops modes because product distributions of a mode-collapsing pair separate faster as $r$ grows (Section 4.2, Theorems 3–5).
- **A formal definition of mode collapse.** For a target distribution $\mathcal{D}$ and a generator $\mathcal{G}$, the pair exhibits $(\varepsilon,\delta)$-mode collapse if there is a set $A$ of inputs with $\mathcal{D}(A)\ge \delta$ and $\mathcal{G}(A)\le \varepsilon$ (Definition 1); the source distinguishes this from mode augmentation, where the generator puts too much mass on a set (Definition 2). This is [[Mode collapse (definition)]].
- **Synthetic experiments.** On a 2D ring of eight Gaussians and a 2D grid of 25 Gaussians, the baseline GAN recovers $6.3\pm0.5$ of 8 and $17.3\pm0.8$ of 25 modes respectively, while PacGAN with packing factor 2 recovers $7.9\pm0.1$ and $23.8\pm0.7$ modes (Table 1, Section 3.1). Increasing the packing factor does not keep improving the 2D ring, where PacGAN2 already recovers almost all modes; on the grid, the source reports that varying the discriminator's parameter count by an order of magnitude shows no significant evidence of improvement, and its preliminary results suggest that the advantage of packing does not primarily stem from the extra parameters (Section 3.1.1).
- **Other experiments.** On stacked MNIST, packing reaches all 1,000 modes in every trial while the baseline DCGAN captures at most 99 on average (Section 3.2). On CelebA, packing increases the measured diversity of generated images and, when the discriminator is small, also improves sample quality (Section 3.3).

## Limits

- The theoretical analysis assumes an optimal discriminator and infinite data samples, and it analyzes the effect of packing through total variation between product distributions, not the dynamics of gradient-based training (Sections 4 and 6.1).
- The paper's metric for synthetic mixtures counts a mode as recovered if a generated sample lies within three standard deviations of its centre, and measures reverse Kullback–Leibler divergence by assigning each sample to its closest mode and comparing the induced mode distribution with the real one; these metrics only apply to datasets with known modes (Section 3).
- The experiments compare against fixed baselines and report standard errors over 10 trials; the source notes that its goal is to isolate the effect of packing, not to outperform state-of-the-art methods (Section 3.1), and that its theoretical results do not explicitly tackle training instability and assume an optimal discriminator and infinite data samples (Section 6.1).

## What this note holds

The bibliographic data are from the arXiv rendering of `1712.04086`; the paper appears in the NeurIPS 2018 proceedings at `https://proceedings.neurips.cc/paper_files/paper/2018`.
