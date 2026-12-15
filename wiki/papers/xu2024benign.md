---
type: paper
title: "Benign Overfitting and Grokking in ReLU Networks for XOR Cluster Data"
authors: [Zhiwei Xu, Yutong Wang, Spencer Frei, Gal Vardi, Wei Hu]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2310.02541"
summary: Proves that a two-layer ReLU network trained by gradient descent on XOR cluster data with flipped labels fits the training set with near-random test error after one step, then reaches exponentially small test error while still fitting it.
review: draft
---

## What it shows

- Studies a two-layer ReLU network of width $m$ with the second layer fixed at independent random signs $\pm 1/\sqrt m$, trained by full-batch gradient descent on the logistic loss from a Gaussian initialization (Section 2.3).
- On XOR cluster data (Definition 2.1): two orthogonal means $\mu_1,\mu_2$ of equal norm $\mu$, each label carrying a mixture of two Gaussians of unit covariance at $\pm\mu_1$ or $\pm\mu_2$, with a constant fraction of the labels flipped, and the input dimension a large polynomial in the sample size under assumption (A2), which is what makes the training points near-orthogonal.
- Proves that under assumptions (A1)–(A6) the classifier is correct on every training point for $1 \le t \le \sqrt n$ steps, has near-random test error at $t=1$, and has test error at most $\exp(-\Omega(n^{0.99}\lVert\mu\rVert^4/d))$ for $Cn^{0.01} \le t \le \sqrt n$ (Theorem 3.1): benign overfitting reached by grokking, after a first step that overfits harmfully.
- Says this is the first guarantee of benign overfitting in neural network classification for a non-linear data distribution, in contrast to the prior works that required a linearly separable distribution, and reads it off a feature-learning analysis: one step gives a non-generalizable linear classifier, later steps learn generalizable features (Section 3, Section 4).

> [!notation]
> - $\mu$ — the norm $\lVert\mu_1\rVert = \lVert\mu_2\rVert$ of the cluster means, written without a subscript by the source. The source writes the means in bold as `\mu_{1},\mu_{2}`.
> - $C$ — a sufficiently large universal constant, on which the assumptions (A1)–(A6) and the time bounds of Theorem 3.1 depend. The source writes it as `C`.

## Limits

The theorem needs an upper bound on the number of iterations: it gives no guarantee as $t \to \infty$, because the proof needs the ratio of the sigmoid losses of the samples to stay close to one, which the source shows only for $t \le \sqrt n$; the paper leaves longer training times to future work (Section 3). The data are four Gaussian clusters with flipped labels and the square of the norm of the mean is at least $Cn^{0.51}\sqrt d$; the architecture is two layers with a fixed second layer, and the analysis is for full-batch gradient descent on the logistic loss.