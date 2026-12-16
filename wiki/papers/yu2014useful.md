---
type: paper
title: "A useful variant of the Davis–Kahan theorem for statisticians"
authors:
  - Yi Yu
  - Tengyao Wang
  - Richard J. Samworth
year: 2015
venue: Biometrika
arxiv: "1405.0680"
doi: 10.1093/biomet/asv008
summary: "A variant of the Davis–Kahan sin-theta theorem whose eigen-gap condition involves only the population eigenvalues, with an extension to singular vectors of rectangular matrices; year: published version, arXiv: 2014 preprint."
review: draft
---

## What it shows

- The Davis–Kahan sin-theta theorem as used in statistics (Theorem 1): the Frobenius norm of the sine of the principal angles between the eigenspaces of a symmetric matrix and its perturbation is at most the size of the perturbation divided by the distance between the population block and the sample eigenvalues immediately outside it, on both sides.
- The variant (Theorem 2): the only eigen-gap condition is on the population eigenvalues, the numerator of the bound on the sine of the principal angles takes the smaller of the operator-norm and Frobenius-norm versions of the perturbation, and the same quantity bounds the distance between the two eigenspaces for some rotation of the sample eigenvectors; the constants are sharp. Corollary 3 states the single-eigenvector case.
- The extension to general real, possibly rectangular matrices (Theorem 4): the same bounds for the principal angles between the corresponding right (or left) singular vectors, with a gap in the squared singular values of the population matrix and a numerator carrying the extra factor twice the largest singular value.
- Section 3 collects statistical uses of the Davis–Kahan theorem — large covariance estimation (Fan et al. 2013), large correlation matrices (Mitra and Zhang 2014), the false discovery proportion (Fan and Han 2013), and, as other similar applications, consistency of sparse covariance matrix estimators (El Karoui 2008), sparse principal component estimation (Cai et al. 2013), the effect of deleting an observation (Wang and Nyquist 1991), and spectral clustering in community detection (von Luxburg 2007; Rohe et al. 2011; Amini et al. 2013; Bhattacharyya and Bickel 2014) — and states that its results "can be applied directly to impose more natural conditions, to simplify the proofs and, in some cases, to improve the bounds" in all of these examples.

## Limits

- The bounds are worst-case: they need an eigen-gap in the population spectrum and say nothing about the case of a vanishing gap, which the paper neither states nor excludes.
- The bounds themselves are deterministic: they carry no probability and treat only the geometry of eigenspaces; the paper's own use of them puts the size of the perturbation behind a high-probability event (it argues with Weyl's inequality that with high probability the sample eigenvalues stay on their side of the population gaps).
- The results concern eigenvectors and singular vectors of symmetric or rectangular matrices; they are silent on eigenvalue *fluctuations* and on finite-sample rates beyond the deterministic bounds.
