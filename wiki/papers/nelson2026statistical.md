---
type: paper
title: "Statistical and structural identifiability in representation learning"
authors: [Walter Nelson, Marco Fumero, Theofanis Karaletsos, Francesco Locatello]
year: 2026
venue: "International Conference on Learning Representations (ICLR) 2026"
arxiv: "2603.11970"
summary: Defines statistical and structural near-identifiability of representations and proves that identifiable outputs constrain encoders up to a rigid map when the decoder is locally bi-Lipschitz.
review: draft
---

> [!notation]
> - $c_D$ — a constant independent of the model and of the local bi-Lipschitz bound.
> - $D$ — the dimension of the representation space.
> - $\Delta$ — the diameter of the representation support.
> - $\alpha$ — the excess of the local bi-Lipschitz constant bound $1+\alpha$ of the decoder over one; the source writes it `L`.

## What it shows

- Defines statistical near-identifiability in the limit: two minimizers of the expected loss have representations within a fixed slack after a transformation from a chosen group, such as linear or rigid maps (Section 3.1, Definition 1).
- If the end-to-end output of a model is statistically identifiable in the limit, the pushforward of the data distribution through the encoder has convex support, and its decoder has a bounded local bi-Lipschitz constant, then the internal encoder is statistically nearly identifiable up to rigid transformations, with a bound $c_D\sqrt{2\alpha+\alpha^2}\,\Delta$ proportional to the square root of the local bi-Lipschitz distortion and the diameter of the representation support (Section 3.1, Theorem 1).
- Applying whitening and independent component analysis to representations that are nearly identifiable up to linear transformations gives near-identifiability up to signed permutations (Section 3.2, Theorem 2).
- With a smooth bi-Lipschitz data-generating process, latent components that are independent and non-Gaussian, and a model that attains perfect reconstruction (structurally identifies the identity function in the limit), statistical near-identifiability extends to structural near-identifiability of the latent factors (Section 3.3, Theorem 3).
- The experiments measure near-identifiability between pairs of trained models, including autoencoders and pretrained models, and apply ICA post-processing to autoencoder latents (Section 4).

## Limits

- The definitions and theorems are about minimizers of the expected loss on the data distribution; the authors state that finite samples and imperfect optimization are not treated (Section 5, Limitations).
- The local bi-Lipschitz assumption on the decoder is difficult to test empirically; the paper argues it is plausible from regularization and dynamical isometry but does not establish it for trained networks (Section 3.1, Section 5).
- The theoretical statement bounds the distance between two representations up to a rigid map, not the distance to the true latent factors except under the stronger data-generating assumptions of Theorem 3.
