---
type: concept
summary: "Test-error curves that rise and fall more than once as model capacity grows."
home: "[[Generalization]]"
prerequisites: ["[[Double descent]]", "[[Bias-variance decomposition]]", "[[Interpolation]]"]
frameworks: ["[[High-dimensional asymptotics]]"]
models: ["[[Linear regression]]", "[[Kernel ridge regression]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A generalization curve can have more than one peak. In linear regression the number and the locations of the peaks can be prescribed by the distribution of the features and the order in which they are revealed, and the minimum $\ell_1$-norm interpolator has several alternating phases of descent and ascent as the number of features grows.

**Multiple descent** is the shape of a risk curve with more than one local maximum as a measure of model capacity grows. Double descent is the case of two peaks; multiple descent is the general case. The curves are not a property of the model family alone: in linear regression with a fixed sample size, above the interpolation threshold the distribution of each newly revealed feature decides whether the risk rises or falls at that step ([[chen2021multiple]]); below it the risk always rises. This places the classical U-shaped curve and the double-descent curve in a larger family of curves that a model family can produce.

## Intuition

A risk curve has a peak where an increase in capacity is followed by a decrease. In the underparameterized regime of linear regression there is no such turn. The risk is the expected squared norm of the smallest vector that reproduces a test input from the training data, and adding a feature adds a constraint on that vector, so the set of such vectors shrinks and the smallest norm cannot fall. The risk is non-decreasing as the number of features grows, whatever the distribution of the data ([[chen2021multiple]], Theorem 1).

Above the interpolation threshold the fit is one of many interpolants, and the effect of a new feature depends on its distribution. The construction of [[chen2021multiple]] makes the two effects explicit: a standard Gaussian feature lowers the risk, and a feature drawn from a trimodal Gaussian mixture raises it, by an amount that can be made arbitrarily large (Theorems 8 and 9 of the source). A curve is therefore a sequence of local decisions, and a sequence of decisions can follow any pattern of ascents and descents.

For the minimum $\ell_1$-norm interpolator the geometry of the fit changes with the ratio of features to samples in a way that the minimum $\ell_2$-norm interpolant does not, and the risk can fall, rise and fall again ([[li2021minimum]]).

## The smallest model that shows it

Take [[Linear regression (definition)|linear regression]] with $n$ training examples and $d$ features, where $n$ is fixed and $d$ grows. The labels are a linear function of the features plus noise of variance $\sigma^2$, and the fit is the [[minimum-norm least squares estimator]]. The [[out-of-sample prediction risk]] $R_d$ of the fit on the first $d$ features is the quantity whose curve is studied.

This is the smallest model in which the effect can be seen exactly. The estimator has a closed form, so the risk can be computed rather than simulated, and the number of features is both the capacity of the model and the dimension of the input. No network and no training algorithm are needed.

Below $d=n$ the curve cannot turn down. Above $d=n$ it can do anything: the construction starts at $d=n+8$ and reveals the features one at a time, each new feature drawn from a standard Gaussian when the risk is to fall and from a trimodal Gaussian mixture when it is to rise. The number of local maxima is the number of rises that are followed by a fall in the chosen sequence. The two results are stated formally below.

The construction is deliberately chosen. The source says that complex curves are rarely observed in practice outside such constructions, and that a realistic curve arises from the interaction between the data and the inductive bias of the estimator.

## Formal statement

The definition fixes what counts as a peak.

![[Multiple descent of a risk curve]]

The first theorem is the monotone part below the interpolation threshold.

![[Underparameterized least squares risk rises with each added feature]]

The second is the construction above it.

![[Linear regression can have any prescribed sequence of ascents and descents]]

A different estimator gives a curve with several phases even without a designed distribution. For the minimum $\ell_1$-norm interpolator in sparse linear regression, the exact asymptotic risk falls, rises and falls again as the number of features per sample grows.

![[The minimum l1-norm interpolator has a triple descent]]

For minimum-norm interpolants in a reproducing kernel Hilbert space, the risk is not known exactly, but an upper bound on it has the same alternating shape when the input dimension grows as a power of the sample size.

![[Minimum-norm kernel interpolants have a multiple-descent risk bound]]

## Evidence and limits

The linear results are theorems about linear regression with a fixed sample size or a proportional limit. They do not concern networks that learn their features, and they do not say that a curve with many peaks is typical. The construction of [[chen2021multiple]] chooses the distribution of every feature, and the paper says that the number and the locations of the peaks are then properties of that choice. The result is a statement about what a model family can do, not about what a given dataset will do.

The result of [[li2021minimum]] is an exact asymptotic characterisation, not a construction: for Gaussian design, Gaussian noise and a sparsity level proportional to the number of features, the limiting risk is the solution of a system of two equations, and the shape of that solution gives the triple descent. The increase between the two descending regions requires the sparsity ratio to be below a threshold that depends on the signal-to-noise ratio. The risk in the source includes the noise variance, which shifts the curve by a constant and does not change its shape.

The kernel result of [[liang2020multiple]] is an upper bound, not a lower bound. The paper states that proving a lower bound with the multiple-descent behaviour remains open, so the bound does not establish that the risk itself has several peaks. The paper's simulations, at a sample size of 5000, show several peaks in the variance of the interpolant at the locations the bound predicts, which is evidence for the shape but not a proof of it.

The empirical literature on deep networks reports a single peak near the interpolation threshold, the shape that [[Double descent in deep networks]] describes, not a sequence of several peaks. Multiple descent in those models would need more than one peak, and no theorem here establishes it. The theorems above are about linear models and fixed-feature kernel models; the gap between them and a network that learns its representation is part of what is not understood.

## Relation to other ideas

- **[[Double descent]].** Double descent is the case of two peaks. The results here show that the same model family and estimator can produce more, and that the number is not fixed by the model family.
- **[[Interpolation]].** The peaks in the construction of [[chen2021multiple]] lie away from the interpolation threshold, from $d=n+8$ onward; the theorem controls the curve there, not at the threshold itself. In [[li2021minimum]] the first descent is at the threshold and the second at a larger ratio of features to samples.
- **[[Benign overfitting]].** Beyond the threshold, the minimum-norm interpolant can predict well because it spreads the fit to the noise over many directions. Multiple descent shows that this improvement need not be monotone: adding features can help, hurt and help again.
- **Regularization.** A tuned ridge penalty removes the peak of double descent in the proportional limit ([[Optimal ridge regression is monotone in the sample size]], [[Optimal ridge regression is monotone in the model size]]). Those results are about a different estimator from the minimum-norm fit, and they show that a tuned penalty can remove the peak in that limit.
- **What is open.** A matching lower bound for minimum-norm kernel interpolants, and a theory of multiple descent for networks that learn their features, are both absent. The construction of [[chen2021multiple]] shows that the number of parameters alone does not fix the shape of the curve: the distribution of the features does.
