---
type: model
summary: "A label that depends on the input through one projection of a hidden signal and a known output function, the setting in which the Bayes-optimal free entropy is known exactly in the proportional limit."
home: "[[Model systems]]"
prerequisites: ["[[Linear regression]]", "[[Single-index models]]"]
frameworks: []
explains: []
review: draft
---

> [!claim]
> A generalized linear model ties the label to the input through one projection of a hidden signal and a known output function, which, in the Bayes-optimal setting, makes its expected free entropy, and with it its information-theoretic limits, computable exactly in the proportional limit.

A generalized linear model is a setting in which the labels are non-linear in the input but the only unknown is still a vector: the label depends on the input through the one projection $x^\top \theta^\star/\sqrt{d}$ of a signal $\theta^\star$, and the known output function $\varphi$ turns that projection, and a noise variable, into the label. Linear regression, the perceptron, real phase retrieval and the sign-less channel are all cases of it, with the output function equal to the identity, to the sign, to the square, and to the absolute value. The signal enters only through one direction, and the posterior over it is a Gibbs distribution whose expected free entropy has a single-letter limit; in the Bayes-optimal setting that limit is known exactly: [[barbier2019optimal]] prove the replica-symmetric formula for it ([[Replica-symmetric free entropy of a generalized linear model]]). The information-theoretic threshold for weak recovery in real phase retrieval is sharp at one half measurement per dimension in the limit of vanishing noise ([[mondelli2019fundamental]]).

## Definition

The model is the target and the output channel; the distribution of the inputs is stated by each result.

![[Generalized linear model (definition)]]

In words, the label is $y = \varphi(x^\top \theta^\star/\sqrt{d}, a) + \varepsilon$: the output function applied to the projection and a noise variable $a$, plus additive Gaussian noise. The signal is drawn from a prior on $\mathbb{R}^d$, so the model has $d$ parameters; the number of samples per dimension is the ratio that the proportional limit fixes. The model is a [[Single-index models (definition)|single-index model]] in which the link may be stochastic: for each value of $a$, $\varphi(\cdot, a)$ is a function of one variable. The [[Linear model with additive noise]] is the case of the identity output function and additive Gaussian noise, with the coefficient vector $\theta^\star/\sqrt{d}$.

Three conditions on the model recur below. The inputs have [[Random design with independent entries]], or the stronger [[Gaussian design for phase retrieval]] when the model is real phase retrieval; the number of samples grows in proportion to the dimension ([[Proportional growth of the sample and the input dimension]]); and the signal is drawn from a prior, a product over its entries for the replica formula ([[Product prior on the signal]]) and the uniform distribution on the sphere of radius $\sqrt{d}$ for the phase retrieval threshold ([[Signal uniform on the sphere]]).

## Why theory uses it

The model is the teacher-student setting of a one-layer network. The output function is the activation, the rows of the design are the inputs and the signal is the vector of weights to be learned; the source presents it this way and notes that a generalized linear model is a basic building block of each layer of a neural network ([[barbier2019optimal]], Section 1). Its interest for theory is that the information-theoretic performance can be computed: the expected free entropy has a single-letter limit, and the source derives the optimal errors from it ([[barbier2019optimal]], Section 2).

Two quantities carry the analysis. The first is the [[Free entropy of a generalized linear model|free entropy]], the expected logarithm of the normalizing constant of the posterior per dimension; it is minus the conditional entropy of the labels per dimension and, up to a constant, the mutual information between the signal and the labels. The second is the [[Replica-symmetric potential of a generalized linear model|replica-symmetric potential]], a function of two scalars: the overlap $q$ between the signal and a draw from its posterior, and the signal-to-noise ratio $r$ of the scalar Gaussian channel that the model decouples into.

The model contains the classical problems in one formula. With the identity output function it is linear regression and with a sign output it is the perceptron; with the absolute value it is the sign-less channel, which [[barbier2019optimal]] calls the real-valued analog of phase retrieval; with a quantized output it is one-bit compressed sensing. The source treats the linear, ReLU, sign-less, symmetric-door and perceptron channels ([[barbier2019optimal]], Sections 1 and 3); real phase retrieval with squared measurements is the case of [[mondelli2019fundamental]].

## What it reproduces

**The exact free entropy.** The central result is that the expected free entropy converges to the extremum of the potential, so that the information-theoretic limit of the model is a single-letter formula.

![[Replica-symmetric free entropy of a generalized linear model]]

The formula is the replica-symmetric one of statistical physics, and the paper proves it for this model rather than deriving it heuristically: it states that establishing the formula "closes these old conjectures" ([[barbier2019optimal]], Section 2.1). The two scalars have a meaning. The overlap $q$ is the correlation per dimension between the signal and a sample from its posterior; the signal-to-noise ratio $r$ is that of the scalar Gaussian channel into which the model decouples. The theorem holds in the Bayes-optimal setting, where the prior and the output channel that define the posterior are the ones that generated the data, and it is a statement about the limit in which the number of samples and the dimension grow in proportion.

**The phase transition of phase retrieval.** In real phase retrieval the output function is the square, $y_i = (x_i^\top \theta^\star/\sqrt{d})^2 + \varepsilon_i$, and the sign of the signal cannot be recovered. The information-theoretic threshold for weak recovery is sharp at one half measurement per dimension.

![[Phase retrieval below one half measurement per dimension is information-theoretically impossible]]

![[A spectral estimator weakly recovers phase retrieval above one half measurement per dimension]]

Below one half measurement per dimension, no estimator of any computational cost does better than the one that ignores the data: the matrix minimum mean-square error tends to one, its value for the trivial estimator, as the dimension grows and then the noise vanishes. Above one half, the principal eigenvector of a weighted empirical covariance matrix, with the pre-processing function of the spectral estimator, has a correlation with the signal that is bounded away from zero. The two statements are in the same limit, first in the dimension and then in the noise, and together they locate the threshold at one half ([[mondelli2019fundamental]], Sections 1–3).

## What it leaves out

- **Depth and feature learning.** The model has one projection and no hidden layer that is trained: the signal is a vector of $d$ parameters, the design is random and independent, and the output function is known. Nothing here says what a deep network does, and the source describes a generalized linear model as a basic building block of each layer of a neural network ([[barbier2019optimal]], Section 1).
- **The Bayes-optimal setting.** The free entropy is that of the posterior built from the true prior and the true output channel. The source says the replica formula "relies on the Nishimori identities and does not hold out of the Bayes-optimal setting" ([[barbier2019optimal]], Section 4). A learner that assumes another prior, or minimizes another loss, is a different problem, and the formula does not describe it.
- **Algorithms.** The free entropy is information-theoretic: it says what the best estimator can do. The phase retrieval threshold is located from both sides, the lower bound information-theoretic and the upper bound attained by the spectral estimator. The source compares its formula with the state evolution of generalized approximate message passing and draws phase diagrams for several output functions ([[barbier2019optimal]], Sections 2.4 and 3); this page states neither that comparison nor those diagrams.
- **The complex case and the finite noise.** The phase retrieval threshold stated here is the real case, and it is the limit of vanishing noise taken after the limit in the dimension; the complex case has a different threshold, and at a positive noise level the information-theoretic lower threshold is the one the source defines in its Eq. (34), which the spectral upper bound matches only as the noise vanishes. The free entropy theorem needs either additive Gaussian noise of positive variance or an output that takes values in $\mathbb{N}$, and it needs a prior with a finite third moment and at least two points of support ([[barbier2019optimal]], Section 4.1 and the supplementary Theorem 1).
- **The optimal errors.** The page states the free entropy and the phase retrieval threshold; it does not state the source's formulas for the minimum mean-square error and the optimal generalization error, which the source derives from the free entropy ([[barbier2019optimal]], Sections 2.2 and 2.3).
- **Sizes other than the proportional one.** The formula is a statement about the limit in which the number of samples and the dimension grow together with a fixed ratio; it says nothing about a fixed dimension or a number of samples that grows faster or slower than the dimension.

## Relation to other ideas

- **Single-index models.** A generalized linear model is a [[Single-index models|single-index model]] whose link may be stochastic: the labels depend on the input through one direction, and the learner's problem is to find it. The single-index model page cites a source that notes its model is "a special class of generalized linear models" ([[benarous2021online]], Section 2.1), and its results are about online gradient descent on that model, which this page does not cover.
- **Linear regression.** With the identity output function the model is [[Linear regression]]. The [[Random design with independent entries]] of this page is weaker than the [[Isotropic features with independent entries]] that the exact risk of minimum-norm least squares needs, and the formula of this page is for the Bayes-optimal estimator, not for least squares.
- **The perceptron.** With a sign output function the model is the [[Perceptron]]. The source evaluates its formula for the binary perceptron and for a Gauss-Bernoulli one and compares the result with message passing ([[barbier2019optimal]], Section 3.3); this page does not state those evaluations.
