---
type: paper
title: "Classifier-Free Diffusion Guidance"
authors: [Jonathan Ho, Tim Salimans]
year: 2022
venue: "arXiv preprint; short version in the NeurIPS 2021 Workshop on Deep Generative Models and Downstream Applications"
arxiv: "2207.12598"
summary: Introduces classifier-free guidance, which combines conditional and unconditional score estimates at sampling time and trades sample quality against diversity on class-conditional image generation.
review: draft
---

## What it shows

- Defines classifier-free guidance as the combination of the conditional and unconditional score estimates with guidance weight `w`, replacing classifier guidance without an auxiliary classifier (Section 3.2, Eq. 6).
- Reports on class-conditional ImageNet that increasing guidance improves Inception score while decreasing sample variety, and that at small guidance it improves FID relative to the unguided model (Section 4.1, Tables 1 and 2; Figures 1, 3 and 5).
- Illustrates guidance on a two-dimensional toy mixture of three isotropic Gaussians, one per class, where increasing guidance moves each conditional density away from the other classes and concentrates its mass in smaller regions (Section 3.1, Figure 2).

## Limits

The theory is a construction and an intuition about an implicit classifier, not a theorem about the distribution sampled by guided diffusion; the authors note that guided score estimates are non-conservative vector fields and need not be the score of any scalar potential (Section 3.2). The experiments measure FID and Inception score on ImageNet and do not separate the mass of modes inside a single conditioning class, and the conditional distribution of each class in the toy example is a single Gaussian rather than a mixture of modes of different widths.
