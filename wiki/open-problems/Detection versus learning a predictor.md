---
type: open-problem
summary: "For which multi-index targets can a low-degree polynomial detect a signal with far fewer examples than it needs to predict a new label?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For which multi-index targets does a low-degree polynomial detect the hidden directions with far fewer examples than any efficient procedure needs to predict a new label?

## The question

A **multi-index target** depends on its input only through the projection onto a low-dimensional subspace: $f^\star(x) = g(Ux)$ for a link function $g$ and a number of unknown directions small compared with $d$ ([[Multi-index model (definition)]]). Two tasks on such a target ask for different things from the same samples. **Detection** asks only whether the planted directions are there at all, or for an estimate with a small but non-vanishing correlation with them ([[Weak recovery of a signal]]); **learning a predictor** asks for a rule whose error on a fresh label is small, which means finding the directions and then fitting the link on them.

No paper states the question of the hub in these words, so this page makes it precise on the model where the two tasks have been measured separately. Take Gaussian inputs, $x \sim \mathcal{N}(0, I_d)$, and a target whose law depends on $x$ only through $Ux$, with a number of directions that stays bounded as $d$ grows ([[Isotropic Gaussian covariates]]). A **detection task** is a pair of hypotheses on the samples: the planted one, in which the input carries a further structure of a stated kind, and a null one built from the same label law with that structure removed. For a multi-index target the detection task of [[damian2025generative]] is planted against null at the last leap of the target: the null keeps every direction already found and makes the residual input independent of the label. The two quantities to compare, as functions of $d$, are:

> [!notation]
> - $g$ — the link function of the multi-index target: a function of the projection onto the unknown subspace.
> - $r$ — the number of relevant directions of the multi-index target, as in [[Multi-index model (definition)]].
> - $n_{\mathrm{det}}$ — the detection threshold: the smallest sample size at which some polynomial test of degree $O(\log(d)^2)$ in the samples separates the two hypotheses.
> - $n_{\mathrm{learn}}$ — the learning threshold: the smallest sample size at which some procedure that runs in time polynomial in $d$ returns a predictor whose excess error on a fresh label tends to zero.
> - $k^\star$ — the generative exponent of a single-index model, or the exponent of the largest leap of a multi-index model: the exponent that sets the detection threshold, in either setting.
> - $\gamma$ — in the spiked covariance model of [[Spiked covariance model (definition)]], the limit of the ratio of the dimension to the number of samples.

The question is: **for which targets do these two differ by more than a constant factor, and by how much?** A target is *detectable but not learnable at a low degree* when $n_{\mathrm{det}} \ll n_{\mathrm{learn}}$ and the gap is a power of the dimension. It is a *low-degree gap* when the hardness that separates them is proved only inside the class of low-degree polynomials, and an *unconditional gap* when it is proved for every polynomial-time algorithm. The question asks which of the two is the right description of the state of knowledge for each target, and where the boundary of each lies.

## What is known

**Detection has a threshold that a low-degree test meets.** For a Gaussian multi-index target, the exponent of the largest leap of the model sets the sample size at which a low-degree polynomial test can detect the planted structure: below it the likelihood ratio of the detection problem is, in $L_2$ of the null, indistinguishable from its own projection onto low-degree polynomials, and no test of degree $O(\log(d)^2)$ separates the hypotheses.

![[Low-degree polynomials detect a Gaussian multi-index model at the leap exponent]]

The same exponent sets the price of an efficient estimator: an algorithm built from a matrix U-statistic over Hermite tensors, iterated over the leaps, recovers the whole index subspace to any accuracy from a sample size of that order, with no prior knowledge of the model ([[damian2025generative]], Theorem 3). For a target whose largest leap has exponent one or two — every polynomial, every intersection of half-spaces, every continuous piecewise-linear link, including a ReLU network with biases — both numbers are linear in $d$ up to a constant ([[damian2025generative]], Proposition 4 and Proposition 5). For the parity of $r$ Gaussian directions the largest leap has exponent $r$, and detection and recovery both cost $d^{r/2}$ samples ([[damian2025generative]], Proposition 4). In that setting, then, the two tasks are known to be of the same order: the low-degree test that detects the last leap is built from the same tensor whose spectrum recovers the subspace.

**The single-index case has an unconditional gap in the other direction.** For a [[Gaussian single-index model (definition)]] whose [[Generative exponent|generative exponent]] $k^\star$ exceeds two, a procedure with no limit on its running time recovers the direction from a number of samples linear in the dimension, while every statistical-query algorithm of polynomial time needs a power of the dimension, and no low-degree polynomial test does either below it, under the low-degree conjecture.

![[Gaussian single-index models have a computational-statistical gap]]

Here $k^\star$ is the generative exponent of [[Generative exponent]], the first degree at which a conditional Hermite moment of the projection given the label is non-zero; it is the exponent of the single largest leap that a single-index model has, and the leap exponent of [[Low-degree polynomials detect a Gaussian multi-index model at the leap exponent]] extends it to several directions.

This is a gap between *statistical* sample size and *efficient* sample size, not between detection and prediction: the unrestricted procedure recovers the direction and the link follows by a regression that costs nothing in the dimension. The same paper constructs, for every $k$, a smooth link whose generative exponent is $k$ ([[damian2024computational]], Theorem 5.1), so the exponent, and with it the scale of the gap, is not bounded.

**Detection can be impossible where a network still learns.** A two-layer network trained by full-batch gradient descent on a reused batch of order $d$ learns every target direction outside the subspace $P^\star$ of directions that carry no correlation with any polynomial transform of the target, and learns none inside $A^\star$ in any finite number of steps.

![[Two reused-batch gradient steps learn the complement of the polynomial-invisible subspace]]

The two subspaces are defined by [[Hard directions of a multi-index target]]. Where they differ, a direction can be learned by a network while no polynomial test of the target's output sees it linearly: the network's advantage is in the joint use of the label and the input through its nonlinearity, not in a correlation a low-degree polynomial can estimate.

**The threshold of one-pass training is higher than the detection threshold.** Online SGD on a two-layer network recovers the direction of a single-index target at a sample size set by the [[Information exponent (definition)|information exponent]] of the target, and fails below it.

![[Online SGD fails below the information-exponent threshold]]

Reusing each batch for two steps lowers the exponent that governs the run: repeated-sample spherical SGD weakly recovers a single-index target of polynomial generative exponent one in $O(d)$ steps and of exponent two in $O(d \log^2 d)$ steps ([[Repeated-sample spherical SGD weakly recovers a single-index target at the polynomial generative exponent rate]]). The sample size that a gradient method needs therefore moves with the algorithm, while the detection threshold does not.

**Detection is not always the cheap task.** In the [[Spiked covariance model]], the model of a signal in Gaussian noise, no test of any kind detects a spike below the threshold $1+\sqrt{\gamma}$ when the spike direction is uniform on the sphere, and above it the top eigenvalue does.

![[No test detects a spike below the BBP threshold under a spherical prior]]

Here the barrier is statistical rather than computational: no amount of computation, and no degree of polynomial, helps below the threshold. The spiked tensor model shows the other kind: the maximum-likelihood estimator recovers the planted vector from a signal-to-noise ratio that is a constant in the dimension, while every estimator has expected loss at least $1/32$ below another constant that depends on the order only ([[No estimator recovers a spiked tensor below a constant signal-to-noise ratio]], [[The maximum likelihood estimator of a spiked tensor recovers the spike above a constant signal-to-noise ratio]]), and the polynomial-time algorithms of the model are analysed separately from that information-theoretic statement.

## What a solution would have to show

A solution would have to give, for a family of multi-index targets with Gaussian inputs and a bounded number of directions, one of two things, and say which it is.

- **A separation.** A target and a pair of hypotheses for it, with a proof that a degree-$D$ polynomial test detects the planted structure from $n_{\mathrm{det}}$ samples, together with a proof that every polynomial-time algorithm needs $n_{\mathrm{learn}} \gg n_{\mathrm{det}}$ samples to return a predictor of vanishing excess error. The second half is the hard half: the existing lower bounds are inside a class of computation — statistical queries ([[Statistical-query algorithms need polynomially more samples for a Gaussian single-index model]]) or low-degree polynomials under a conjecture ([[damian2024computational]], Section 7) — and none rules out every polynomial-time algorithm. A separation proved for one target would already answer the question for it; the [[Generative exponent|generative exponent]] of [[damian2024computational]] shows that such targets exist for every exponent in the single-index case, and [[damian2025generative]] extends the construction of the exponent to the multi-index case through the leaps.
- **An equivalence.** A proof that for a class of targets every efficient learner's sample complexity is bounded below by the low-degree detection threshold, so that detection and learning are of the same order and the question has the answer "no gap" on that class. The nearest result is the matching of [[Low-degree polynomials detect a Gaussian multi-index model at the leap exponent]] with the U-statistic of [[damian2025generative]]: it covers recovery of the subspace, and the paper writes that the step from the subspace to the whole predictor, whose cost may be exponential in the number of directions, is future work (Section 6).

What every candidate statement leaves out is the link. A predictor has to fit $g$ on the recovered subspace, a regression in $r$ variables whose sample cost is dimension-free but may be exponential in $r$ ([[damian2025generative]], Section 5.2); the wiki holds no result that ties the cost of that step to the detection threshold. An unconditional statement would also have to say what happens at the boundaries of the current knowledge: targets whose largest leap has exponent exactly two, where the low-degree bound and the algorithm meet at a linear sample size, and targets with a number of directions that grows with the dimension, which [[damian2025generative]] leaves out.

## Approaches tried

**Low-degree polynomials as a proxy for computation.** The framework predicts a computational threshold by the degree at which the likelihood ratio of the planted and the null hypothesis stops being close to its low-degree projection. It was developed on hypothesis-testing problems and applied to single-index models in [[damian2024computational]], which proved the detection bound of Theorem 3.5 there under the low-degree conjecture, and to multi-index models in [[damian2025generative]], which extended it to the leap decomposition and matched it with an algorithm. It stopped at the class itself: the bound says nothing about algorithms outside low-degree polynomials, and the source says that degrees growing faster than $\log d$ are a step towards ruling out all noise-tolerant polynomial-time algorithms rather than the rule-out itself ([[damian2025generative]], Section 3).

**Statistical queries.** The query model gives unconditional lower bounds inside its own class: $d^{k^\star/2}$ samples for a single-index model of generative exponent $k^\star$ ([[Statistical-query algorithms need polynomially more samples for a Gaussian single-index model]]), and a matching algorithm, the partial-trace estimator, that attains the rate ([[A partial-trace estimator recovers a Gaussian single-index model at the computational threshold]]). It stopped at the mismatch the source names: the partial-trace algorithm includes power iterations, which are not statistical queries, so the comparison of the algorithm with the bound is not exact ([[damian2024computational]], Section 7). For the multi-index case, [[damian2025generative]] reports that a translation of its low-degree bound into query bounds picks up extra dimension factors for asymmetric structures, as in tensor PCA, and cites query lower bounds of order $\Theta(d^{k^\star})$ queries (reference [41] in its numbering).

**Spectral estimators on Hermite tensors.** The efficient side of the gap is built by transforming the label, taking Hermite tensors of the input, and reading the leading eigenspace: the partial-trace estimator of [[damian2024computational]] for one direction, and the matrix U-statistic over disjoint pairs of samples of [[damian2025generative]] for a subspace, iterated over the leaps. These algorithms attain the detection threshold in the dimension, and their constants depend on the model in a way the source conjectures can be exponential in the number of directions ([[damian2025generative]], Section 4.2). They are not gradient-based, so they say nothing about what training a network does.

**Gradient methods, and the exponent they see.** Online SGD on a two-layer network is governed by the information exponent of the target, which is at least the generative exponent, and fails below its threshold; reusing each batch lowers the exponent a run has to pay for, to the polynomial generative exponent, and two reused-batch steps reach every direction outside $P^\star$ ([[dandi2024benefits]]). These results locate the sample size of a particular algorithm, above the detection threshold, and none of them proves a lower bound for gradient methods that is unconditional: the barrier for a network is still stated through the class of polynomial or analytic transforms of the target.
