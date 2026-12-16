---
type: paper
title: "Post-mortem on a deep learning contest: a Simpson's paradox and the complementary roles of scale metrics versus shape metrics"
authors: [Charles H. Martin, Michael W. Mahoney]
year: 2021
venue: "arXiv preprint, arXiv:2106.00734"
arxiv: "2106.00734"
doi: 10.48550/arXiv.2106.00734
summary: "Splits the weighted spectral-exponent metric into a scale metric (log spectral norm) and a shape metric (mean power-law exponent) on contest models, and finds a Simpson's paradox that the weighted metric removes."
review: draft
---

## What it shows

- On approximately 150 pretrained vision models from a public deep-learning contest — 96 VGG-like models on CIFAR-10 (Task1) and 54 stacked `Conv2D(1,1)` models on SVHN (Task2), partitioned into subgroups of fixed depth in which the solver and regularization hyperparameters listed in Table 4 vary — the scale metric `LogSpectralNorm` (mean over layers of $\log_{10}\lambda_{\max}$) and the shape metric `Alpha` (mean over layers of the fitted power-law exponent $\alpha$) can move in opposite directions (Section 2, Table 4, Figure 2).
- Within each fixed-depth subgroup, the mean power-law exponent decreases with increasing test accuracy, in agreement with heavy-tailed self-regularization theory, while the log spectral norm increases, at best, with increasing test accuracy — the source notes some fits are poor and names one possible exception, the Task2 6xx group, which it argues is overtrained — in disagreement with the bound-based expectation that a smaller norm is better. Across all models of Task2 pooled together, both trends reverse: the exponent increases and the log spectral norm decreases with test accuracy, a Simpson's paradox. For Task1 the pooled trends keep their subgroup direction (Section 4.2, Figures 4 and 5).
- The weighted exponent $\hat{\alpha}$ — which combines the exponent and the log spectral norm by weighting each layer's exponent by its log largest eigenvalue — removes the Simpson's paradox of the Task2 models in the contest data (Section 4.3, Figure 7).

> [!notation]
> - $\alpha$ — the power-law exponent fitted to a layer's empirical spectral density, as in [[Power-law exponent of a weight spectrum]].
> - $\hat{\alpha}$ — the weighted power-law exponent, $\hat{\alpha} = \frac{1}{L}\sum_{l=1}^{L}\alpha_l\log_{10}\lambda_{\max,l}$ over the $L$ layers, where $\lambda_{\max}$ is the largest eigenvalue of the layer's normalized correlation matrix.

## Limits

- The analysis is correlational on a fixed corpus of contest models whose training protocols, data and test accuracies the paper takes as given: it reports no controlled retraining that varies depth, scale or shape one at a time, and no mechanism for why the exponent tracks accuracy within a fixed depth.
- The "shape" metric is the mean power-law exponent over layers and the "scale" metric is the mean log spectral norm over layers. The paper removes weight magnitude from Alpha by normalizing the eigenvalue vector and using a scale-invariant PL exponent, though it does not isolate the aspect ratio of an individual layer's weight matrix; its subgroups sometimes change the shapes and widths of weight matrices as well as solver hyperparameters (Section 2, Section 3.1).
- The source's own interpretation of the paradox — that scale metrics capture coarse architectural changes such as depth while shape metrics capture fine solver-hyperparameter changes, and that weighting one by the other corrects for this — is presented as an explanation of the corpus and as a direction for future work rather than as a theorem (Section 5).
