---
type: paper
title: "Approximability of Discriminators Implies Diversity in GANs"
authors: [Yu Bai, Tengyu Ma, Andrej Risteski]
year: 2018
arxiv: "1806.10586"
summary: "Shows that if a discriminator class approximates Wasserstein distance on a generator class, small IPM rules out mode dropping, and designs such discriminators for several generator families."
review: draft
---

## What it shows

- Defines restricted approximability: a discriminator class has it with respect to a generator class when its integral probability metric is bounded both above and below by increasing functions of the Wasserstein distance, vanishing at zero (Section 1.2, Eq. (5)).
- Shows that under restricted approximability, a small IPM between the data and the learned generator implies they are close in Wasserstein distance, so the generator cannot have dropped a significant fraction of well-separated modes; with a bounded-capacity discriminator this extends to empirical IPMs with a generalization bound (Section 1.2, Eq. (5) and following discussion).
- Designs discriminator classes with restricted approximability for Gaussian distributions, exponential families, invertible neural-network generators and injective neural-network generators, giving polynomial sample complexity in several cases (Sections 3 and 4, Theorems 3.1, 3.2, 4.2 and 4.5).
- Reports synthetic and controlled experiments in which the test IPM correlates with Wasserstein distance or KL divergence, and conjectures that lack of diversity in practice may come from optimization suboptimality rather than statistical inefficiency (Sections 1.3 and 5).

## Limits

- The diversity guarantee is conditional on the IPM of the learned generator being small; it does not prove that gradient-based training reaches a small IPM.
- The guarantee is at the level of the population or empirical IPM under restricted approximability, not a statement about a finite training trajectory whose discriminator is updated alongside the generator.
- The source assumes the data distribution belongs to the generator class in much of the development (the realizable case), and its main neural-network results concern invertible or injective generators.
- The arXiv record carries no journal reference or venue.
