---
type: framework
summary: "Bounds on the expected gap between test and training error in terms of the mutual information between the training sample and the hypothesis a learning algorithm returns."
home:
  - "[[Frameworks]]"
  - "[[Generalization]]"
prerequisites: ["[[Generalization gap (definition)]]", "[[Information theory basics]]"]
status: partial
review: draft
---

> [!claim]
> A bound on the mutual information between the training sample and the hypothesis a learning algorithm returns bounds the expected gap between its test and training risk, and the bound can be tightened by measuring the information of each example separately or by conditioning on a supersample, which makes the information always finite.

**Information-theoretic generalization bounds** control the expected [[generalization gap (definition)|generalization gap]] of a learning algorithm by how much its output depends on its input: the less the returned hypothesis says about the training sample, the smaller the gap the bound allows. The dependence is measured by mutual information, so the bounds are stated without a model system or an architecture, and the information is the one number through which the algorithm, the hypothesis class and the data distribution enter. The framework began with the observation of Russo and Zou, reported by [[xu2017information]], that the mutual information between the output of an algorithm and the empirical risks of the hypotheses bounds the bias of adaptive data analysis, and [[xu2017information]] extended it to the information between the whole sample and the output. Two refinements followed: the information of each training example separately, whose bound [[bu2020tightening]] show is never larger, and the conditional information between the output and the choice of a training half of a supersample, which [[steinke2020reasoning]] introduce and which is bounded for every algorithm.

## The idea

A learning algorithm is a randomized map from a sample $S$ of $n$ examples to a hypothesis $f$. Its [[input-output mutual information]] $\mathrm{I}(S; f)$ is zero when the output is independent of the sample and grows as the output reveals more of it. [[xu2017information]] turn this number into a bound on the expected gap through a decoupling estimate (their Lemma 1): if the loss is sub-Gaussian, then the difference between the expected loss on the sample and on a fresh example is at most a constant times the square root of the information between the two random variables that the loss is a function of. The first statement below is the result of applying that estimate to the sample and the output.

![[Generalization error is bounded by the input-output mutual information]]

The bound holds for any hypothesis class, any sample size and any algorithm, and for any data distribution under which the loss is sub-Gaussian for every hypothesis (every distribution if the loss is bounded); the hypothesis class, the algorithm and the distribution enter only through the information. It says that an algorithm overfits only if its output carries information about its input: [[xu2017information]] put it as the less dependent the output is on the input, the better the algorithm generalizes, and [[steinke2020reasoning]] describe the opposite extreme as an algorithm that reveals all of its input, which allows arbitrary overfitting. [[xu2017information]] present the trade-off between fitting and generalizing this way: the expected population risk is the expected empirical risk plus the gap, and the information is the quantity that the second term is controlled by.

The first tightening, which [[bu2020tightening]] develop and compare with the whole-sample bound, measures the dependence one example at a time: instead of the information between the whole sample and the output, the bound of [[Generalization error is bounded by the individual-sample mutual information]] uses the information between each example and the output, and averages the square roots.

![[Generalization error is bounded by the individual-sample mutual information]]

The second statement, [[The individual-sample bound is at least as tight as the input-output bound]], compares the two bounds: the average over the examples is never larger than the bound that uses the whole sample. [[bu2020tightening]] prove it by the chain rule for mutual information and Jensen's inequality, and it needs nothing of the algorithm.

![[The individual-sample bound is at least as tight as the input-output bound]]

The comparison matters because the input-output information can be infinite while the algorithm generalizes, as [[bu2020tightening]] show. They give the example of estimating the mean of a Gaussian vector: the empirical risk minimizer is a deterministic function of the sample, so its information with the sample is infinite and the first bound is vacuous, while the information with one example is finite and the second bound is not. The same observation leads [[steinke2020reasoning]] to condition on a supersample.

![[Generalization error is bounded by the conditional mutual information of a supersample]]

The conditional version replaces the sample by a supersample of twice as many examples and asks how much the output reveals about which half was used, given the whole supersample. That choice has $n$ fair coins, so the conditional information is at most $n \log 2$ for every algorithm, however the output depends on the sample, and [[steinke2020reasoning]] show that it still bounds the expected gap for a bounded loss. In their terms, conditioning normalizes the information content of each example to one bit, which is what the unconditional information lacks.

## A worked example

The example [[bu2020tightening]] give for the refinement is the estimation of a mean, worked out in their Section 4. The examples are $n$ independent draws of a Gaussian vector in $d$ dimensions with an unknown mean and covariance $\sigma^2 I_d$, the loss is the squared distance, and the algorithm returns the sample mean. The expected gap can be computed exactly, and it is $2\sigma^2 d/n$: the estimator generalizes, and its gap falls as the inverse of the sample size.

The input-output information of this algorithm is infinite. The sample mean is a deterministic function of a continuous sample and has a continuous distribution, so the mutual information is infinite, as [[bu2020tightening]] state; the loss, the squared distance between the hypothesis and the example, is also not sub-Gaussian for every hypothesis. The bound of [[Generalization error is bounded by the input-output mutual information]] is therefore infinite and says nothing. The information between the sample mean and one example is finite, and [[bu2020tightening]] compute it as $(d/2)\log(n/(n-1))$, which tends to zero as the sample grows. The bound of [[Generalization error is bounded by the individual-sample mutual information]] is then finite, and it falls as $1/\sqrt{n}$: the paper notes that this is slower than the $1/n$ of the true gap, so the bound is finite but not tight.

The example also shows what the bound is not. It is a statement about the expected gap over the draw of the sample and the randomness of the algorithm, and in this example the algorithm is deterministic, so all of the expectation is over the sample. The bound of [[Generalization error is bounded by the conditional mutual information of a supersample]] requires a loss in a bounded interval, so it does not apply to this squared loss as stated; the source's extension to unbounded losses (its Corollary 5.3) needs the expected square of the supremum of the loss over hypotheses, which is infinite for this loss on all of $\mathbb{R}^d$. [[steinke2020reasoning]] make the contrast in general: the conditional information is at most $n \log 2$ for every algorithm, while the unconditional information can easily be infinite.

## What it has explained

### Algorithm design as a control on information

The framework gives a rule for designing an algorithm: minimize the empirical risk plus a penalty on the information between the output and the sample. [[xu2017information]] solve the relaxation of this problem in which the information is replaced by the divergence of the algorithm from a prior, and find that the minimizer is the Gibbs algorithm, which draws the hypothesis from a prior tilted by the negative empirical risk, with the reciprocal of the inverse temperature as the multiplier of the penalty (their Theorem 5). For a loss in the unit interval they bound its input-output information by twice the inverse temperature, and they report a bound on its expected gap of the inverse temperature over twice the sample size, from earlier work they cite (their Eq. (28)). The same paper describes preprocessing the sample and post-processing the output as ways to reduce the information, since the data-processing inequality bounds the information of the composed map by that of either part.

### One framework for capacity, compression and stability

The conditional version covers the classical routes to a generalization bound. The first is the capacity of the class: [[steinke2020reasoning]] prove that a class of bounded VC dimension has an empirical risk minimizer whose conditional information grows only with the logarithm of the sample size, so that, combined with the bound of [[Generalization error is bounded by the conditional mutual information of a supersample]], it gives a generalization bound that the paper calls tight up to that logarithm.

![[Empirical risk minimization over a class of bounded VC dimension has bounded conditional mutual information]]

The same paper bounds the conditional information of a compression scheme that keeps $k$ examples by $k$ times the logarithm of twice the sample size, and of any algorithm that is differentially private, concentrated differentially private, average leave-one-out KL stable or total-variation stable by the sample size times a parameter of the stability notion (their Theorems 1.5 and 1.7). It presents this as the reason to prefer the conditional measure: the unconditional information cannot be bounded for a class of bounded VC dimension, because a proper consistent learner for threshold functions has information that grows with the size of the domain, as the paper reports from earlier work.

### Bounds that can be estimated

The individual-sample bound is the one that can be computed from data. [[bu2020tightening]] estimate it for logistic regression with a nearest-neighbour mutual information estimator and compare it with the measured gap, and they note that the information between the whole sample and the output is between vectors whose dimension grows with the sample size, which makes it hard to estimate. Their Section 6 reports that the estimate follows the same trend as the gap as the sample grows.

## Where it stops working

- **The unconditional bound is vacuous for deterministic algorithms whose output has a continuous distribution.** [[bu2020tightening]] and [[steinke2020reasoning]] both make this the motivation for their refinements: if the output is a deterministic function of a continuous sample and has a continuous distribution, the input-output information is infinite, so the bound of [[Generalization error is bounded by the input-output mutual information]] says nothing, although the algorithm may generalize well.
- **The bounds are loose.** For estimating a Gaussian mean the individual-sample bound falls as $1/\sqrt{n}$ while the gap falls as $1/n$, as [[bu2020tightening]] report; the framework shows that a finite bound exists, not that it is close to the gap.
- **There is no high-probability bound from the conditional information.** [[steinke2020reasoning]] state that a bound in expectation cannot give a failure probability below the conditional information divided by $n$, and that high-probability bounds need a different measure; the bounds above are in expectation, or in probability with a polynomial dependence on the inverse confidence.
- **The conditional information does not compose adaptively.** [[steinke2020reasoning]] show that it composes for algorithms run independently on the same sample and is preserved by post-processing, but a sequence of analyses each informed by the previous output is not covered; they propose a universal variant for that case.
- **The bounds are stated for an abstract hypothesis space and loss.** [[xu2017information]], [[bu2020tightening]] and [[steinke2020reasoning]] state them for any algorithm and any loss that meets their conditions, and none of them evaluates a bound for a trained deep network on a real task; the examples in [[bu2020tightening]] are a Gaussian mean, a Gaussian process on the circle, logistic regression on a two-dimensional synthetic problem, and stochastic gradient Langevin dynamics.
