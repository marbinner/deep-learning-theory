---
type: paper
title: "Synthesizing the preferred inputs for neurons in neural networks via deep generator networks"
authors: [Anh Nguyen, Alexey Dosovitskiy, Jason Yosinski, Thomas Brox, Jeff Clune]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016)"
arxiv: "1605.09304"
summary: Improves activation maximization by optimizing the latent code of a deep generator network trained to invert the encoder of the network being visualized, so that the synthesized images look like real images instead of high-frequency noise.
review: draft
---

## What it shows

- Introduces deep generator network activation maximization (DGN-AM): a generator network is trained to invert the encoder of the network being visualized, and the preferred input of a unit is synthesized by optimizing the generator's latent code so that the generated image activates the unit (Sections 2 and 3).
- Reports that optimizing in the latent space of the generator gives qualitatively better images than optimizing in pixel space, and that optimizing fully-connected-layer codes produces coherent global structure while convolutional-layer codes produce repeated fragments (Section 3.1).
- Reports that the prior trained on ImageNet generalizes to other datasets and somewhat to different network architectures without relearning, and that the DGN-AM images look almost real, shown side by side with the top-9 real validation images that activate the same unit (Sections 3.2 to 3.4 and Figure S23).
- Reports that the synthesized images can be used to identify what a hidden unit detects, for example that a unit that fires for TV screens also fires for people on TV (Section 3.4 and Figure 6).

## Limits

- As the survey of [[nguyen2019survey]] reports, the images synthesized by DGN-AM have limited diversity: they are qualitatively similar to the real top-9 validation images that activate the same unit.
- The paper does not compare its images with those of other activation maximization methods beyond the pixel-space optimization, and judges quality qualitatively.