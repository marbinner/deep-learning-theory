---
type: concept
summary: "A taxonomy of what interpolating noise does to test error: nothing, bounded harm or unbounded harm."
home: "[[Generalization]]"
prerequisites: ["[[Interpolation]]", "[[Benign overfitting]]"]
frameworks: ["[[Kernel methods]]", "[[High-dimensional asymptotics]]"]
models: ["[[Kernel ridge regression]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A rule that interpolates noisy training labels is in exactly one of three classes: benign, in which the harm vanishes; tempered, in which a fixed factor of the noise remains; or catastrophic, in which the harm grows without bound.

**Tempered and catastrophic overfitting** is the name for the middle and worst of the three classes that [[mallinar2022benign]] place every interpolating rule in. The class is a property of the rule's *limit*: the expected test risk of a rule trained on $n$ samples, as $n \to \infty$, measured against the noise in the labels. A rule is **benign** when that limit is the risk the labels' noise alone forces, the risk of the best predictor of the noisy labels; **tempered** when the limit is finite but strictly above it, so that the interpolation costs a fixed factor of the noise and no more; and **catastrophic** when the limit is infinite, or in classification the risk of guessing a label at random, so that the interpolation costs everything. The three classes are exhaustive, and which one a rule falls into is a property of the rule's interaction with the data: the same network trained to interpolation overfits in a tempered way, and the same network stopped early fits benignly. The middle class is named for its shape: the noise's harmful effect is tempered but still nonzero, and the taxonomy completes the picture that [[Benign overfitting]] and [[Catastrophic overfitting]] describe at the two ends.

The taxonomy answers a question that [[Benign overfitting]] and [[Double descent]] describe from the other side. Both describe what happens when a model is large enough to interpolate: the test error falls past the interpolation threshold, and under conditions on the data it can fall to the noise floor. The taxonomy asks the question in the limit and asks it of every rule: when the model interpolates the noise, how much noise is left in the prediction once the sample size has grown? It is a question about the *class* of the rule rather than about its risk at one sample size, and the answer splits the rules into three, which [[mallinar2022benign]] tabulate: ridge regression and early-stopped networks benign, power-law kernels and the Laplace kernel tempered, the Gaussian kernel and critically parameterized regression catastrophic.

## Intuition

The class of a rule is read off its **noise profile** ([[Noise profile]]): the limiting expected test risk as a function of the level of artificial label noise added to the training targets. Add noise of level $\sigma$ to the labels, train, and let the sample size grow: the profile is the limiting risk $\mathsf{P}(\sigma)$ as a function of $\sigma$. A benign rule has $\mathsf{P}(\sigma) = \sigma^2$ in regression, the risk of the noise alone; a tempered rule has a profile that stays above $\sigma^2$ but finite, and a catastrophic rule has a profile that grows without bound as $\sigma$ grows. The profile is a limit of the risk over training sets at one size, and the shape of the curve is the shape of the limit: a line through the origin of slope one is benign, a line of larger slope is tempered, and a curve that rises without bound is catastrophic.

The paper gives no general mechanism that says which class a rule falls into; what it gives are conditions on the rule, and for kernel regression those conditions are conditions on the spectrum of its kernel. Theorem 3.1 splits the rules by the decay of the eigenvalues and the size of the penalty: a positive ridge parameter, or a spectrum that decays like $i^{-1}$ times a power of a logarithm, gives the noise variance in the limit; a power-law spectrum with no penalty gives a finite limit above the noise variance; and a decay at least as fast as $i^{-\log i}$ gives an infinite limit. The source's own examples of the three classes follow from these consequences: ridge regression benign, the Laplace kernel and the ReLU neural tangent kernel ridgeless tempered, and the Gaussian kernel ridgeless catastrophic. [[mallinar2022benign]] compute the limit exactly in the smallest model in which it can be computed, kernel regression.

## The smallest model that shows it

The smallest model that shows all three classes at once is ridgeless kernel regression with a power-law spectrum. Take [[Kernel ridge regression (definition)|kernel ridge regression]] with no penalty, the [[Gaussian design ansatz]], the [[Squared loss|squared loss]] and [[Additive label noise with mean zero|label noise]] of variance $\sigma^2$, and expand the target in the eigenbasis of the kernel, which has eigenvalues $\nu_i = i^{-a}$ with $a > 1$. The next statement gives the limiting risk exactly.

![[A power-law kernel spectrum is tempered with a fixed excess]]

The limit is $a\,\sigma^2$: the noise variance times the exponent of the spectrum; the factor by which the kernel overfits the noise is $a-1$ (the excess $(a-1)\sigma^2$), fixed at each exponent and growing with it but never without bound. The interpolation costs the extra $(a-1)\sigma^2$, and the cost does not depend on the target function: the target's coefficients drop out of the limit, which the proof shows. The profile of this rule is the line of slope $a\sigma^2$ against $\sigma^2$, the tempered case in its simplest form.

Change one thing and the class changes. With a positive ridge penalty, or with a spectrum that decays like $i^{-1}$ times a power of a logarithm that grows without bound, the limit falls to the noise variance:

![[A ridge penalty or a slowly decaying spectrum fits benignly]]

The clause holds under the source's Assumption A.1, which the statement above carries: the target places no weight on the zero modes of the kernel. The source gives no mechanism beyond the clause itself: the positive penalty and the slowly decaying spectrum are the two conditions it states, and each gives the noise variance in the limit. The logarithmic correction is the boundary case: it is the slowest decay that is still benign, and [[mallinar2022benign]] note that no well-known kernel in a finite dimension has a decay slower than every power law with exponent greater than one, so finding one in closed form is an open problem. At the other end of the spectrum, a decay at least as fast as $i^{-\log i}$ gives an infinite limit: the Gaussian kernel is the familiar example, since its spectrum decays faster than any power law and its ridgeless fit is [[Catastrophic overfitting|catastrophic]].

The same three classes appear outside the kernel setting, and the source's experiments show them there too. A Wide ResNet trained to interpolation on binary SVHN with flipped labels has a noise profile that stays positive as the training set grows, and the same network stopped early has one that tends to zero:

![[Interpolating networks on noisy SVHN overfit in a tempered way]]

![[Early stopping acts as an effective ridge and fits benignly]]

The reading the source gives is that early stopping acts as an effective ridge penalty for wide networks, which is the mechanism the first of the two statements above identifies for the kernel setting; the source presents the reading as a consequence of its Theorem 3.1 rather than as a theorem of its own, and its own Limitations section says that its results for deep networks are entirely empirical.

## Formal statement

The taxonomy is a definition of three classes, and each class has a statement that puts a rule in it. The definitions of the three are [[Benign overfitting]], [[Tempered overfitting]] and [[Catastrophic overfitting]]; the statement that separates them by the shape of the spectrum is the next one.

![[Benign, tempered and catastrophic overfitting are separated by the effective ranks]]

[[zhou2023agnostic]] characterize the three classes by the first effective rank of the spectrum, $r_k$ as in [[Effective rank of a covariance]]: the class is decided by whether $k/r_k$ tends to zero, to a finite positive limit, or to infinity as $k \to \infty$. The theorem resolves an open problem of [[mallinar2022benign]], who observed the three classes and left their characterization open; its setting is the same kernel regression with a tuned penalty, and its limit is the overfitting coefficient $\mathcal{E}_0$ of [[The cost of overfitting is bounded by the overfitting coefficient]], which bounds the cost of overfitting from above. The two descriptions agree on the examples they share: the power-law spectrum of [[A power-law kernel spectrum is tempered with a fixed excess]] has $k/r_k$ tending to the exponent $a - 1$, a finite positive limit, and so is tempered under both.

The third class is not a vacuum. The interpolating minimum description length rule of [[manoj2023interpolation]] is a rule that interpolates by principle, and its limit is exactly twice the Bayes error under random label noise:

![[Interpolating minimum description length converges to twice the Bayes error under random label noise]]

The rule is tempered: its error does not go to the Bayes error, but it stays strictly below one half for every noise level below one half, so the overfitting is bounded. The source compares it with the 1-nearest-neighbour rule and with the observed behaviour of certain neural networks, and says the interpolating MDL predictor converges to sampling from the posterior, which yields up to twice the Bayes error.

## Evidence and limits

The kernel results are heuristic in the sense [[The cost of overfitting is bounded by the overfitting coefficient]] describes: they are proved about the omniscient risk estimate, which the source derives from a statistical-physics calculation under the [[Gaussian design ansatz]] and calls nonrigorous, and their proofs rest on the universality assumption that the eigenfunctions can be replaced by structureless Gaussian random variables, which the source's own Limitations section says ought to be checked for each kernel. The power-law result's limit, $a\,\sigma^2$, is the quantity the source reads as the factor by which the kernel overfits target noise; the factor is bounded, which the source notes can be assembled from earlier results of Jacot et al. (2020), though those give no value for the constant.

The network results are empirical and small. The source's Limitations section says that its results for deep neural networks are entirely empirical, on datasets of at most moderate size, and the noise profiles of the interpolating and early-stopped ResNets are read from finite but large sample sizes, since the limit cannot be computed exactly. The limiting profile of the interpolating networks is roughly linear in the noise level, which the source notes is not what a profile has to look like and leaves unexplained; in the regression setting the profile is a line whose slope is the exponent of the spectrum, smaller than the slope one in classification. The source reads the tempered profile of the interpolating MLPs on the synthetic sphere task as heuristically consistent with the power-law NTK spectra of wide ReLU networks in the NTK regime, and the benign profile of the early-stopped networks with the result of Ji et al. (2021) that certain wide and shallow ReLU MLPs are consistent when early-stopped; neither reading is proved.

The heuristic the source states after its Theorem 3.1 — that decay slower than every power law with exponent greater than one is benign, power-law decay tempered, and decay faster than every power law catastrophic — is left unproved, and [[mallinar2022benign]] note that no well-known kernel in a finite dimension has a decay slower than every power law with exponent greater than one. The open problem is to find one in closed form, which would give a ridgeless kernel regression that overfits benignly.

The taxonomy is a statement about the limit as the sample size grows, and it says nothing about the error at one sample size: a rule can be badly harmed by noise at every finite size and still have a benign profile. The source estimates the limit from finite but large sample sizes, and the classification of a rule is a statement about its behaviour in the limit, not about its test error on the dataset at hand.

## Relation to other ideas

- [[Benign overfitting]] is the favourable class of the taxonomy: the limiting risk is the noise floor. This page is the question of which class a rule is in; [[Benign overfitting]] is the statement of what the benign class means and when a rule is in it.
- [[Tempered overfitting]] and [[Catastrophic overfitting]] are the other two classes, each a definition of its own; this page is the taxonomy that holds the three together.
- [[Double descent]] is the curve of the test error against model capacity, whose peak is the interpolation threshold. The taxonomy asks the question the curve raises: past the threshold, how much of the noise is left in the limit.
- [[Interpolation]] is the regime the taxonomy concerns: a rule that interpolates is in exactly one of the three classes.
- [[Effective ridge regularization]] is the mechanism that puts a rule in the benign class: the unused directions of an overparameterized model act as a ridge penalty on the rest, which is what [[A ridge penalty or a slowly decaying spectrum fits benignly]] says makes the limit fall to the noise variance.
- [[Early stopping]] is the algorithmic side of the same mechanism: the finite training time acts as an effective ridge for wide networks, which is why the early-stopped networks of [[Early stopping acts as an effective ridge and fits benignly]] fit benignly while the interpolating ones do not.
- [[Kernel regression learning curves]] compute the per-mode error of kernel ridge regression from the spectrum; the taxonomy reads the limit of that error as the sample size grows and classifies it.
- [[Minimum description length]] is the framework of the third statement on this page: the interpolating minimum description length rule is tempered by [[Interpolating minimum description length converges to twice the Bayes error under random label noise]], a rule with no spectrum to analyze.
- [[Label noise and implicit regularization]] is the general question of what the optimizer does with noisy labels; the taxonomy classifies the answer by the limit of the expected risk.