---
type: paper
title: "Benign Overfitting in Two-layer Convolutional Neural Networks"
authors: [Yuan Cao, Zixiang Chen, Mikhail Belkin, Quanquan Gu]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2202.06526"
doi: 10.52202/068431-1830
summary: Proves a signal-to-noise threshold for benign overfitting of a two-layer convolutional network trained by gradient descent on a two-patch data model, with a matching harmful regime below it, outside the neural tangent kernel regime.
review: draft
---

## What it shows

- Studies a two-layer convolutional network, one filter set per patch and the second layer fixed at $+1/m$ and $-1/m$, with the activation $\max(0,z)^q$ for $q>2$, trained by full-batch gradient descent on the logistic loss from a Gaussian initialization (Section 3).
- On the data model of its Definition 3.1, one patch a signed signal $y\mu$ and one patch a Gaussian noise vector orthogonal to $\mu$, it splits the filters of the trained network into the initialization, the signal direction and the noise directions (Definition 4.1) and tracks the coefficients of that decomposition through training.
- Proves that under its Condition 4.2 on the dimension, the sample size, the width, the step size and the initialization scale, if $n\,\mathrm{SNR}^q = \tilde\Omega(1)$ then within $\tilde O(\eta^{-1}m\sigma_0^{-(q-2)}\lVert\mu\rVert_2^{-q}+\eta^{-1}\varepsilon^{-1}m^3\lVert\mu\rVert_2^{-2})$ steps the training loss falls below $\varepsilon$, at least one filter learns the signal, and the test loss is at most $6\varepsilon+\exp(-n^2)$, while at the end of the interval the noise coefficients stay small (Theorem 4.3).
- Proves the opposite regime: if $n^{-1}\mathrm{SNR}^{-q}=\tilde\Omega(1)$ then the network memorizes the noise, does not learn the signal, still drives the training loss below $\varepsilon$, and has test loss of constant order (Theorem 4.4); together the two theorems are a phase transition in the signal-to-noise ratio.
- States that the analysis is not in the neural tangent kernel regime: the distance of the weights from their initialization can be as large as a polynomial in the width, and the analysis does not linearize the network (Section 4).

> [!notation]
> - $z$ — the argument of the activation, the pre-activation of one filter on one patch. The source writes it in bold as `\mathbf{z}` where it is a vector.
> - $q$ — the exponent of the polynomial activation $\max(0,z)^q$, with $q > 2$. The source writes it as `q`.
> - $\mu$ — the signal direction: the vector that the signal patch of every point is a signed multiple of. The source writes it in bold as `\bm{\mu}`.
> - $\mathrm{SNR}$ — the signal-to-noise ratio $\lVert\mu\rVert_2/(\sigma_{\mathrm{p}}\sqrt d)$, the norm of the signal over the typical norm of the noise patch. The source writes it upright as `\mathrm{SNR}`.
> - $\varepsilon$ — the accuracy that the training loss is driven below. The source writes it as `\epsilon`.
> - $\sigma_0$ — the standard deviation of the Gaussian initialization of the filters. The source writes it as `\sigma_{0}`.
> - $\sigma_{\mathrm{p}}$ — the standard deviation of the noise patch. The source writes it as `\sigma_{p}`; the wiki writes the subscript upright, because $p$ alone is the number of parameters.

## Limits

The result is for one data model of two patches and one architecture: a two-layer convolutional network with a fixed second layer and the polynomial activation $\max(0,z)^q$, $q>2$, in which the signal direction $\mu$ is the same at every point and the noise patch is Gaussian and orthogonal to it. Both theorems hold under the joint Condition 4.2, which requires the dimension to be a large polynomial in the width and the sample size, and the positive result is a bound at some time $t$ in an interval rather than a statement about the limit of training. The paper's own future work asks for other data models and for a generalization of the analysis to deep convolutional networks.