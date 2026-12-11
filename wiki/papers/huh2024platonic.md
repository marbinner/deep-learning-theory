---
type: paper
title: "The Platonic Representation Hypothesis"
authors: ["Minyoung Huh", "Brian Cheung", "Tongzhou Wang", "Phillip Isola"]
year: 2024
venue: "Position paper, International Conference on Machine Learning (ICML) 2024"
arxiv: "2405.07987"
summary: Argues that representations of AI models are converging across architectures, objectives and modalities, and derives what a contrastive learner represents under an idealized model of the world.
review: draft
---

## What it shows

- A survey of measured alignment: different architectures and objectives can have compatible representations (model stitching, Section 2.1), and alignment among models grows with transfer performance (78 vision models on Places-365 and VTAB, Figure 2).
- Alignment between a language model and a vision model, measured by a mutual $k$-nearest-neighbor metric on a paired image-caption dataset (Wikipedia captions), grows as the language model's bits-per-byte on OpenWebText improves (Section 2.3, Figure 3).
- Under an idealized world of bijective observations of a latent event sequence, a contrastive learner whose inner-product kernel approximates the log odds ratio of co-occurrence represents the [[Pointwise mutual information kernel|pointwise mutual information kernel]] of the co-occurrence distribution (Section 4.2, Equations 3 to 8).
- In that idealized world every bijective modality has the same kernel up to a constant offset, so the kernels of the representations of different modalities coincide (Section 4.2, Equations 7 and 8).
- A sufficient condition under which the kernel plus a constant is positive semi-definite, and hence exactly representable as inner products of features (Proposition F.1, Appendix F.2).
- Color co-occurrence in images and in language recovers roughly the same perceptual layout of colors (Appendix D, Figure 8), and denser captions align a language model with its image better than sparse ones (Appendix E, Figure 9).

## Limits

- The hypothesis is a position: the convergence trends are assembled from other papers' measurements and the authors' own mutual nearest-neighbor measurements, and no theorem connects alignment to scale or to a shared endpoint.
- The alignment measured in the cross-modal experiments reaches a score of $0.16$ on a metric whose maximum is $1$, which the authors leave as an open question whether this is strong alignment with noise or alignment with major differences left to explain (Section 6).
- The derivation of Section 4 holds only for bijective observation functions and discrete events; the authors discuss lossy and stochastic observations as a limitation (Section 6).
- The paper lists what it calls the counterexamples: different modalities may carry different information, not all modalities are converging yet, special-purpose models may not converge, and the measure of alignment is itself contested (Section 6).
- The three candidate mechanisms for convergence — capacity, multitask scaling, simplicity bias — are proposed, not tested (Section 3).
