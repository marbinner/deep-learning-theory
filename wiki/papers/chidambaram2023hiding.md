---
type: paper
title: "Hiding Data Helps: On the Benefits of Masking for Sparse Coding"
authors:
  - "Muthu Chidambaram"
  - "Chenwei Wu"
  - "Yu Cheng"
  - "Rong Ge"
year: 2023
venue: "International Conference on Machine Learning (ICML 2023)"
arxiv: "2302.12715"
summary: "Shows that over-realized sparse coding can overfit noise under reconstruction loss while a masked objective recovers the ground-truth dictionary as the signal grows."
review: draft
---

## What it shows

- Studies sparse coding with an over-realized learned dictionary larger than the ground-truth dictionary, measuring recovery error by the average distance from each ground-truth atom to the closest learned atom up to sign (Eq. (2.2)), and defines the standard population reconstruction loss over $k$-sparse codes (Eq. (3.1)).
- Under a restricted-isometry condition on the ground-truth dictionary with sparsity $k=o(d/\log(\text{number of atoms}))$, arbitrary distribution on $k$-sparse codes and Gaussian measurement noise (Assumption 3.1), proves that when the learned dictionary is sufficiently over-realized there exists a learned dictionary with strictly smaller reconstruction loss than the ground-truth one but recovery error bounded away from zero by order $\sigma^2$ (Theorem 3.2, Corollary 3.4).
- Proposes a masked objective that decodes a sparse code from the unmasked coordinates of the measurement and evaluates reconstruction on the masked complement (Eq. (3.3)–(3.4)).
- Under a coherence condition on the restriction of the dictionary to the unmasked coordinates used for decoding, and Gaussian sparse codes with arbitrary support distribution (Assumption 3.5), proves that as the signal variance tends to infinity, approximate minimizers of the masked objective have recovery error tending to zero (Theorem 3.6).
- Compares the two objectives on synthetic sparse coding experiments across parameter regimes, reporting better ground-truth recovery for the masked algorithm, most visibly as over-realization increases (Section 4).

## Limits

- The positive result is a population statement for Gaussian sparse codes on a support drawn from an arbitrary distribution over size-$k$ subsets, and Gaussian measurement noise; the source notes that extending it beyond Gaussian codes and hard sparsity with orthogonal matching pursuit is left open (Section 5).
- The masking result separates the coordinates used for decoding from those used for the reconstruction loss, which differs from the pixel-reconstruction MAE of vision; the proof relies on the independence of measurement noise across coordinates.
- The paper proves that approximate minimizers of the masked population loss recover the dictionary in the high-signal limit; it does not prove convergence of a particular finite-sample optimizer, and the experiments use sampled masks at each iteration rather than the theory's fixed mask.
