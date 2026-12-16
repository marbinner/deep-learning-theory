---
type: paper
title: "Accuracy on the wrong line: On the pitfalls of noisy data for out-of-distribution generalisation"
authors: [Amartya Sanyal, Yaxi Hu, Yaodong Yu, Yian Ma, Yixin Wang, Bernhard Schölkopf]
year: 2025
venue: "AISTATS (PMLR 258)"
arxiv: "2406.19049"
summary: "Shows that label noise with nuisance or spurious features can turn the accuracy-on-the-line trend into a negative correlation, accuracy on the wrong line, and proves a lower bound on OOD error that noisy interpolation satisfies."
review: draft
---

## What it shows

- Shows empirically, on Colored MNIST with label noise up to 0.25 and on the FMoW-CS dataset with label noise of 0.5 and a spurious region–label correlation, that when models interpolate the noisy labels the accuracies on the in-distribution and on the shifted test sets become inversely correlated, "accuracy on the wrong line", while without label noise they stay positively correlated; on FMoW-CS the positive correlation persists when the noisy data is not interpolated (early stopping, stronger regularization, smaller widths) (Sections 2.1, 2.2).
- Shows that scaling to larger datasets does not mitigate the negative correlation and may exacerbate it: dataset size grows the nuisance density and sensitivity of the learned model, raising ID accuracy and lowering OOD accuracy at the same time (Section 1, Section 4, Figure 5).
- Proves that for a sparse linear classifier with bounded nuisance sensitivity, a shift mean misaligned with its nuisance weights and small margins, the probability that a correctly classified point is misclassified under the shift is at least $1 - \exp(-\Gamma)$ with $\Gamma$ growing in the nuisance density and sensitivity (Theorem 1), and that label-noise interpolation makes the nuisance-sensitivity lower bound hold for the min-$\ell_2$-interpolator with high probability (Proposition 3).
- Argues that spurious correlations alone are not enough: spurious correlations without label noise leave the two accuracies positively correlated, and FMoW without the spurious correlation shows almost zero correlation between them (Figure 10, Appendix B).

> [!notation]
> - $\Gamma$ — the quantity of Theorem 1 that grows with the nuisance density and sensitivity and sets the lower bound $1 - \exp(-\Gamma)$ on the misclassification probability under the shift.

## Limits

- The theorem is about a sparse linear classifier with coordinates split into a signal subspace and a nuisance subspace, a shift that leaves the signal coordinates untouched, and three conditions on the learned weights; it is a lower bound on the error of one point, not an error rate.
- The paper cites [[miller2021accuracy]] as the work that first demonstrated the linear correlation of ID and OOD performance, and builds on the accuracy-on-the-line phenomenon it names; it does not discuss that paper's conjecture.
- The linear experiments use an $\ell_1$-penalized logistic regression on synthetic data of the authors' construction; the FMoW models are fine-tuned from ImageNet checkpoints, so they are not trained by empirical risk minimization from random initialization on the training distribution alone.
