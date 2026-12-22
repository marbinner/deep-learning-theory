---
type: paper
title: "Grokking in Linear Estimators -- A Solvable Model that Groks without Understanding"
authors: [Noam Levi, Alon Beck, Yohai Bar-Sinai]
year: 2023
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2310.16441"
summary: Solves the gradient flow of a linear student trained on a linear teacher and shows that its test accuracy rises long after its training accuracy, because the accuracy counts errors below a threshold.
review: draft
---

## What it shows

- Computes the training and generalization loss of a linear student of a linear teacher under gradient flow on Gaussian inputs, by averaging over the [[Marchenko-Pastur distribution]] of the eigenvalues of the training covariance (Section 3.1.1).
- Defines accuracy as the share of points with a squared error below a threshold, and gives the delay between the two accuracies, for small thresholds, as a function of the ratio of input dimension to samples. The delay diverges as the ratio goes to one: [[A linear student of a linear teacher groks, with a delay set by the ratio of dimension to samples]] (Sections 3.1.2 and 3.1.3, Appendix B).
- Reads the late rise of the accuracy as a property of the measure and not as a transition in the network: [[The grokking jump can be an artifact of thresholding two losses that decay together]] (Abstract, Sections 3.1.4 and 5).
- Finds that the delay depends on the output dimension non-monotonically, with a maximum at one output dimension (Section 3.2).
- Adds weight decay. Below a ratio of one, it leaves both losses at a nonzero value, the generalization loss at the higher one, so perfect generalization is lost for small thresholds. Above a ratio of one, it improves generalization, on a time scale of one over the weight decay, and suppresses grokking (Section 3.3).
- Extends the formulas to a two-layer linear network and compares them with runs of that network and of one with tanh activation (Section 4, Figure 5).

## Limits

The predictions hold strictly for gradient flow and large samples, with Gaussian inputs, the squared loss and an accuracy defined by a threshold. The derivation uses approximations that the paper does not bound. The authors call their results beyond the one-layer linear model preliminary. They leave large learning rates, other optimizers, correlated or non-Gaussian data, and softmax or cross-entropy measures to later work (Section 5).
