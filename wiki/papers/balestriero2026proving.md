---
type: paper
title: "Proving and Improving the Platonic Representation Hypothesis with JEPAs"
authors: ["Randall Balestriero", "Yann LeCun"]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.39302"
summary: "Proves a platonic representation theorem for JEPAs trained on shared positive views, and shows next-token prediction is a bad-view JEPA that aligns only partly and inefficiently with scale."
review: draft
---

## What it shows

- Defines a finite set of world states with positive probability for every state and at least two modalities that observe the world through injective renderings. A [[Joint-embedding predictive architecture (definition)|JEPA]] of one modality minimizes a prediction term plus an anti-collapse term, both invariant to rotations of the embedding, over positive pairs drawn from a symmetric distribution on world states whose marginals are the world probabilities (Section 2.1, Equation 1).
- The Platonic Representation Theorem (Section 2.1): when the modalities observe one finite world rendered injectively, share positive pairs, reach population optima, and have minimizers unique up to rotation, separate JEPA encoders learn the same embedding up to one rotation each — their embeddings agree on every world state after one orthogonal transformation per modality. For whitened JEPAs with second-order anti-collapse and a spectral gap, the minimizers are the top-$k$ eigenvectors of the normalized adjacency matrix of the positive-pair graph, unique up to rotation (Section 2.1; Appendix A.2).
- When the modalities' positive pairs differ, the misalignment after the best rotation is bounded by the mismatch of the positive-pair kernels and the spectral gap (Section 2.2, with 300 random finite worlds numerically below the bound).
- Next-token prediction is a bad-view JEPA, with a prefix and its continuation as positives and the softmax log-partition as anti-collapse; positive pairs that corrupt a single observation spend embedding dimensions on modality-specific nuisance, while two observations of one scene do not (Sections 2.3 and 2.4). This is offered as an explanation of why language models align with vision only partly and mostly through scale.
- Empirically, good views align better across modalities, and a 109M-parameter text JEPA trained on the texts of 940M web images reaches higher [[Representational similarity|alignment]] than every language model evaluated up to 72B parameters and than CLIP's text encoder; a scaling law in the fraction of good views and samples seen predicts 85 unseen runs within seed noise (Sections 3 and 4). One linear map with orthonormal rows, the only part fitted on image–caption pairs, joins frozen DINOv2 and DINOv3 image encoders to a language model fine-tuned on text alone and reaches CIDEr 0.838 on COCO; with no pairs, the shared geometry of unpaired images and captions finds a rotation on a pair-free benchmark, where the 109M text JEPA beats every zero-shot accuracy reported by Schnaus et al. (Section 5).

## Limits

- The theorem is stated in an idealized setting: a finite world, injective renderings, shared positive pairs, population optima, identity predictor, and minimizers unique up to rotation. The authors say that JEPAs used as world models, which predict one embedding from the other through a learned predictor, often conditioned on an action, are not covered (Section 2.1), and that minimizers under LeJEPA's full-distribution constraint are left as an assumption rather than proved (Section 2.1).
- Finite-sample training is not covered by the theorem; the experiments validate good views and scaling on finite text and image data rather than proving convergence of trained networks to the population minimizer.
- DINOv2 and image encoders trained with crops of a single photograph are called bad-view JEPAs in the paper's sense; good image views need several observations of each scene, and scaling good-view image JEPAs is left to future work (Section 2.3).
- The empirical comparisons mostly vary the text encoder against a frozen DINOv2, and the paper notes that a linear map between unequal embedding dimensions is outside the theory (Section 2.1 through 2.3 and Section 3).
