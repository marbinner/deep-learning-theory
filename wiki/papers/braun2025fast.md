---
type: paper
title: "Fast Escape, Slow Convergence: Learning Dynamics of Phase Retrieval under Power-Law Data"
authors: [Guillaume Braun, Bruno Loureiro, Ha Quang Minh, Masaaki Imaizumi]
year: 2025
venue: "arXiv preprint"
arxiv: "2511.18661"
doi:
summary: "For phase retrieval with power-law input variances, proves that gradient flow fits the labels quickly while the weights stay wrong in the many directions of small variance, which are then learned one after another."
review: draft
---

## What it shows

The model is one squared linear unit, trained by gradient flow on the population squared loss. The inputs are Gaussian, with variances that fall as $i^{-a}$ for $a > 1$.

> [!notation]
> - $\varepsilon$ — the distance of the overlaps from their final value.
> - $a$ — the exponent with which the input variances fall.

- **Proposition 2**: the loss has no local minimum other than the target and its negative.
- **Proposition 3**: the equations of the overlaps form an infinite list that cannot be closed with a fixed number of overlaps, in contrast to isotropic inputs.
- **Theorem 1 and Proposition 4**: the overlaps leave zero after a time of order $\log d$, and reach their final value up to an error $\varepsilon$ in a further time that does not grow with $d$, as long as $\varepsilon$ is not smaller than about $d^{-(a-1)/2}$. The error of the weights has hardly changed by then ([[Phase retrieval with power-law inputs fits the labels while the weak directions are still unlearned]]).
- **Theorem 2**: afterwards the error of the weights falls as a sum of exponentials with rates proportional to the input variances ([[In phase retrieval with power-law inputs the weight error falls along the spectrum after the labels are fitted]]).
- Simulations show similar curves for online SGD (Appendix E.2).

## Limits

- The theorems are for gradient flow on the population loss. There is no sample size and no noise of the gradient in them.
- The model is a single neuron with the right activation. It learns one direction, along whose components in the input spectrum the slow phase runs.
- The slow phase concerns the error of the weights and not the loss.
- Theorem 2 with the bounds of its proof follows the weights down to an error of order $\varepsilon$. It does not say how they go on below that level.
