---
type: paper
title: "A Neural Scaling Law from the Dimension of the Data Manifold"
authors: [Utkarsh Sharma, Jared Kaplan]
year: 2020
venue: arXiv preprint
arxiv: "2004.10802"
summary: "Predicts a model-size exponent of at least about four over the data manifold's intrinsic dimension, measures both in teacher-student models and CNNs, and measures the dimension of GPT-type models against an exponent from elsewhere."
review: draft
---

## What it shows

- A toy calculation: a Lipschitz function on a $d_{\mathrm{ID}}$-dimensional set approximated by a piecewise-linear function of $p$ parameters has a squared error that falls as $p^{-4/d_{\mathrm{ID}}}$, because the side of a cell falls as $p^{-1/d_{\mathrm{ID}}}$ and the error of a piecewise-linear fit is quartic in the side.
- The conjectural extension to networks: if a neural network with rectified linear units performs regression on a data manifold of intrinsic dimension $d_{\mathrm{ID}}$, its risk in the underfitting regime falls as $R(p) \propto p^{-\alpha}$ with $\alpha \gtrsim 4/d_{\mathrm{ID}}$, and with equality expected in the generic case (Prediction 1, Eq. (1.2)).
- Further predictions: the largest $p$ at which the power law holds grows so that its logarithm is proportional to $d_{\mathrm{ID}}$; the exponent does not depend much on architecture except through $d_{\mathrm{ID}}$; and for a product data manifold with a sum of target functions the exponent is four over the largest dimension of a factor, not the total dimension.
- Tests: in teacher-student experiments with random fully connected teachers and students, four over the exponent is close to the intrinsic dimension measured from the students' final hidden layer, for both cross-entropy and mean-squared-error losses; the relation also holds for simple CNNs on CIFAR-10, and for GPT-type language models the inequality is satisfied ($d_{\mathrm{ID}} \geq 90$ against four over the exponent about $53$) but far from equality.

> [!notation]
> - $\alpha$ — the scaling exponent: the loss falls as $p^{-\alpha}$ in the number of parameters $p$.
> - $d_{\mathrm{ID}}$ — the intrinsic dimension: the dimension of the manifold on which the points lie.

## Limits

- The theory is called conjectural by its authors: the toy calculation bounds the error of a piecewise-linear approximation, and the step to a trained network is not proved.
- The intrinsic dimension is not observed directly. The paper estimates it with the two-nearest-neighbour and maximum-likelihood methods, reports that the estimate is accurate for $d \lesssim 20$ and tends to underestimate larger dimensions, and lists several sources of statistical and systematic error (Appendix C).
- For language models the predicted equality fails in the direction the inequality allows: the measured intrinsic dimension exceeds $4/\alpha$, and the paper says it does not know whether this is due to the transformer's structure, the data manifold's own structure, or an oversimplification of the theory (Section 3.4).
- The data manifold is a property of the dataset and the task together, and the paper says it may not be described by a single intrinsic dimension: measuring the dimension of one contiguous passage of text gives about $7$, against more than $90$ when measuring across sequences (Section 3.4).
