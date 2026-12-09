---
type: result
summary: The second moment matrix of the logit derivatives of a trained classifier has a few outliers, a right bulk and a left bulk, each attributable to one of the four terms of its three-level decomposition.
rigor: empirical
provenance: published
source: "[[papyan2018full]]"
locator: "Section 4 and Figure 1"
about: ["[[Hessian spectrum]]"]
assumes: ["[[Spectrum measured on the cross-entropy loss of a classifying network]]", "[[Spectrum estimated by Lanczos quadrature, not computed exactly]]"]
unreported: [data, target, initialization, algorithm]
architectures: ["[[Convolutional networks]]"]
review: draft
---

For VGG11 trained on CIFAR10 with 136 examples per class, the second moment matrix $G$ of the logit derivatives — the term that carries the outliers of the Hessian spectrum — splits into four parts, and each part of its spectrum comes from one of them: the outliers from a rank-$C$ part $A_1$, the right bulk from $B_2$ and the left bulk from $B_1$, while the fourth part $A_2$ is negligible.

Fixing the sample size and training for more epochs makes the two bulks separate; fixing the epoch and taking more samples draws them closer.

```quote
Specifically, we show that $G$ has a surprisingly simple structure, with outliers due to $A_{1}$ and two bulks due to $B_{1}$ and $B_{2}$ ($A_{2}$ is negligible). [...] We find that fixing sample size and increasing the epoch causes the bulks $B_{1}$ and $B_{2}$ to separate. While fixing the epoch and increasing sample size causes the two bulks to draw closer.
```

> [!notation]
> - $G$ — the second moment matrix of the logit derivatives: the term of the [[Generalized Gauss-Newton decomposition]] of the Hessian that carries its outliers.
> - $A_1$, $A_2$, $B_1$, $B_2$ — the four terms into which the source decomposes $G$, a mean part and a covariance part at each of two levels: the level of classes and the level of logit coordinates.

## Method

The spectra are the log spectra of $G$ and of $G$ with parts subtracted from it, estimated by Lanczos quadrature on the rank-$C$ deflated operator, for VGG11 trained on CIFAR10 at 136 examples per class. The decomposition of $G$ into $A_1$, $A_2$, $B_1$ and $B_2$ is proved in Appendix A of the source from the Hessian of the multinomial logistic loss, and each part is a sum of at most $C$ rank-one matrices or an average of covariance matrices.

## Remarks

- This is a statement about the second moment matrix and not about the Hessian. [[The Hessian spectrum of a deep network is a dense bulk plus a few isolated outliers]] states that the outliers of the Hessian belong to $G$; this note states what the spectrum of $G$ itself looks like.
- [[papyan2019measurements]] gives the account of where the outliers of $G$ come from: $G$ is a second moment matrix and not a covariance, so the means of its columns matter, and those means fall into $C$ clusters whose Gram gives the top-$C$ eigenvalues.
- The paper reports that the covariance of the gradients varies during training, against an earlier claim that it stays approximately constant.
- The dynamics of the two bulks are read off one figure per sample size, for one architecture and one data set.