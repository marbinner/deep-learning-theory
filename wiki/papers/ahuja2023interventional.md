---
type: paper
title: "Interventional Causal Representation Learning"
authors: [Kartik Ahuja, Divyat Mahajan, Yixin Wang, Yoshua Bengio]
year: 2023
venue: "Proceedings of the 40th International Conference on Machine Learning, PMLR 202:372–407"
arxiv: "2209.11924"
summary: Proves that latent factors behind an injective polynomial decoder are identifiable up to affine transformations, and, with interventional data, up to permutation, shift and scaling or block affine transformations.
review: draft
---

## What it shows

- The paper sets up causal representation learning as observations rendered by an injective decoder from latent variables, with observational and interventional distributions of the latents (Section 3, Eqs. (1)–(3)).
- Theorem 4.4 shows that a polynomial reconstruction autoencoder with a finite-degree polynomial decoder whose coefficient matrix has full column rank identifies the latents up to an invertible affine transformation, provided the latent support has non-empty interior (Assumptions 4.1–4.2, Constraint 4.3).
- Theorem 5.3 shows that, with a hard $do$ intervention that fixes one latent coordinate and a non-empty interior of the support of the unintervened latents, the encoder identifies the intervened latent up to shift and scaling when it is constrained to be constant on the interventional support (Constraint 5.1, Assumption 5.2).
- Theorem 5.8 shows block affine identification under imperfect interventions that render the support of the intervened latent independent of some other latents, and Theorem 6.3 shows permutation, shift and scaling identification from observational data whose latent support is pairwise independent.
- The experiments train autoencoders on polynomial-decoder data and on images of two balls from a rendering engine, and measure linear and permutation-based fit between learned and true representations (Section 8).

## Limits

The theorems are population statements about an autoencoder that exactly solves the reconstruction identity on the supports of the data; they do not bound the error of an autoencoder trained on a finite sample or by gradient descent. The identification guarantees are equivalence classes, and the assumptions on the support of the latents and on the decoder are conditions on the data-generating process. The empirical results are on synthetic polynomial data and rendered images with a ResNet-18 or MLP encoder, not on natural data.

## Relations

The paper builds on the impossibility results of nonlinear ICA and unsupervised disentanglement cited as [[locatello2019challenging]] and on identifiability with auxiliary variables. The paper cites [[scholkopf2021towards]] for the emerging field of causal representation learning.
