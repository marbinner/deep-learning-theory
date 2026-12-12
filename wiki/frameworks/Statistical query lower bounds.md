---
type: framework
summary: "The limits of learning by statistical queries, and what gradient methods cannot learn."
home: "[[Frameworks]]"
prerequisites: []
review: draft
---

> [!claim]
> A learner that sees the data only through noisy estimates of expectations is bounded below by a dimension of the concept class: a class whose functions are nearly pairwise uncorrelated needs a number of queries that grows with that dimension, and where a continuous law of the data replaces the class, the first non-zero degree of its Hermite expansion sets the number of samples that such a learner needs.

**Statistical query lower bounds** are statements about what a learner can do when it never sees an example. The learner asks an oracle for the expectation of a function of an example, with values in $\{-1, 1\}$, within a tolerance, and the oracle answers with some value in that range: the model is the [[Statistical query algorithm (definition)|statistical query algorithm]], defined by [[reyzin2020statistical]] from Kearns's model and used by [[barak2022hidden]] in the form of [[Statistical query algorithm (definition)]]. A lower bound in this model says that every learner of this kind, however it is written, needs a number of queries that the structure of the problem forces: at least $(s\tau^2 - 1)/2$ for a class whose [[Statistical query dimension|statistical query dimension]] is $s$ ([[Statistical query dimension bounds the number of queries]]), and at least $\Omega(d^{k})$ queries, counted as $Q/\tau^2$, to solve the $(d,k)$-sparse parity problem at tolerance $\tau$ ([[Sparse parity needs exponentially many statistical queries]]). The two bounds are of different kinds. The dimension bound is a worst-case bound over the algorithms of the model, for the distribution the dimension is taken with respect to; the parity bound is for the uniform distribution, and the single-index bound is for statistical-query algorithms of the given query and signal range, under the source's heuristic that the VSTAT oracle measures the complexity of an algorithm that uses $n$ samples. None is a formula for a risk, and none is a statement about every algorithm: noiseless parities are learnable in polynomial time by Gaussian elimination, outside the model ([[reyzin2020statistical]], Observation 16). The bounds do bear on gradient methods: the survey lists gradient descent among the approaches whose analogue can be implemented through a statistical query oracle ([[reyzin2020statistical]], Section 3.3), and [[barak2022hidden]] note that gradient descent with insufficient gradient accuracy suffers the same lower bound, so it is essentially a statistical query algorithm (Appendix A.1). What the bounds rule out and what the wiki's article [[Computational-statistical gaps]] compares are set out below; the model itself is on [[Statistical query framework]].

## The idea

A lower bound of this kind turns the structure of a problem into a count of answers. The structure is orthogonality: functions that are nearly uncorrelated under the distribution cannot be told apart by one noisy expectation, because a single query correlates with only a small fraction of them at once. The count is what each answer can rule out. The two statements of the page are the two forms this takes, one for a class of functions and one for a law of the data.

The quantity that measures the structure for a class is its statistical query dimension.

![[Statistical query dimension]]

The bound turns the definition into a count of queries through one remark, which the proof of the survey makes explicit: a query that correlates with at least $\tau$ in absolute value with a set of the functions can correlate with at most $2s/(s\tau^2 - 1)$ of them, by the Cauchy–Schwarz inequality and the bound on the pairwise correlations, so an answer rules out only that many functions and the learner has to ask again for each group ([[reyzin2020statistical]], Section 3.1.1).

![[Statistical query dimension bounds the number of queries]]

The bound grows with the tolerance: at $\tau = s^{-1/3}$ the bound is $(s^{1/3} - 1)/2$ queries, which is a cube root of the dimension, and the survey states exactly this case (Theorem 12). The survey records classes of high dimension: the parity functions on $n$ bits have dimension $2^{n}$, and decision trees and DNF formulae of size $n$ have dimension at least $n^{c \log n}$ ([[reyzin2020statistical]], Observations 16, 17 and 18); deterministic finite automata on $n$ nodes have dimension at least $2^{cn}$ (Observation 19).

## A worked example

The smallest worked example is a discrete one, with no continuous distribution at all. The task is [[Sparse parity (definition)|the $(d,k)$-sparse parity problem]]: recover a hidden set of $k$ relevant bits from noiseless examples whose label is the parity of that set. Under the uniform distribution the parities are orthogonal, so a guessed set gives no feedback unless it is exactly the hidden set ([[barak2022hidden]], Section 2). The bound says that a statistical query algorithm cannot do much better than exhaustive search over the $\binom{d}{k}$ candidate sets (Appendix A.1).

![[Sparse parity needs exponentially many statistical queries]]

The same orthogonality that makes the problem hard is the Fourier statement that [[Fourier analysis of Boolean functions|the Fourier analysis of Boolean functions]] builds on: the parities are an orthonormal basis of the cube, so a parity is a single Fourier component and is orthogonal to every parity of a different set. The source states the property of the problem and quotes the count that follows from it: each query has a non-trivial correlation with only a $1/\tau^2$ fraction of the possible parities, so an SQ algorithm that uses $Q$ queries of tolerance $\tau$ satisfies $Q/\tau^2 = \Omega(d^{k})$ (Appendix A.1).

The lower bound is a statement about one class of algorithms. The same problem is statistically easy — $\Theta(k \log d)$ samples identify the hidden set — and noiseless parities are learnable in polynomial time by Gaussian elimination, which is not a statistical query algorithm ([[barak2022hidden]], Section 2 and Appendix A.1). The source adds, separately, that learning sparse *noisy* parities is believed to be computationally hard — a conjecture of Alekhnovich's that the source states but does not prove — at a noise level of $o(1)$ or $n^{-\delta}$ (Appendix A.1).

The second worked example replaces the class with a law of the data. In a [[Gaussian single-index model (definition)|Gaussian single-index model]] the label depends on the input only through the projection $w^\star \cdot x$ onto one unknown direction, and the law of the pair (projection, label) carries a [[Generative exponent|generative exponent]] $k^\star$: the first degree at which a conditional Hermite moment of the projection given the label is non-zero. The lower bound reads the exponent off the law and counts the samples.

![[Statistical-query algorithms need polynomially more samples for a Gaussian single-index model]]

The source's proof bounds the statistical-query dimension of the model: the $\chi^2$ divergence between two planted models with directions $w$ and $w'$ expands in the Hermite moments of the law, with the first non-zero term of order $d^{-k^\star/2}$, and a family of directions built from spherical codes realizes the dimension ([[damian2024computational]], Lemma 3.1, Lemma E.3 and Section 3.2). The exponent is a property of the law and not of the link alone: the source constructs, for every $k$, a smooth bounded link whose model has exponent $k$ ([[damian2024computational]], Theorem 5.1).

## What it has explained

**Why the bounds bear on gradient methods.** The survey lists gradient descent, expectation–maximization, support vector machines, linear and convex optimization, Markov-chain Monte Carlo, simulated annealing and "pretty much everything else, including PCA, ICA, naive Bayes, neural net algorithms and $k$-means" among the approaches whose analogue can be implemented through a statistical query oracle, and Gaussian elimination variants, hashing and bucketing among the few without one (Section 3.3). It states, with the qualification that stochastic gradient descent as it is run is technically not a statistical algorithm and a noisy variant of it is what the oracle implements, that most of its other techniques seem to be implementable with statistical queries, and that this helps explain why there are no algorithms for many natural classes, including decision trees and DNF, which have high SQ dimension and are therefore difficult to learn with current techniques even in the absence of noise (Section 3.3). [[barak2022hidden]] make the same point for gradient descent on sparse parities: when the accuracy of the gradients is not sufficient, gradient descent suffers the same lower bound, so it is essentially a statistical query algorithm (Appendix A.1).

**Why a statistical query algorithm is a noise-tolerant algorithm.** The model was introduced for noise tolerance, and the reduction runs in the direction that makes it useful: an algorithm that learns with statistical queries can be run on examples whose labels are flipped at a known rate, by correcting each answer for the noise.

![[Statistical query learnability implies learnability under classification noise]]

The proof corrects the average on the part of the sample whose answer depends on the label, and leaves the rest alone; the noise rate must be known and below one half. The converse does not hold: parities are PAC-learnable by Gaussian elimination and are not efficiently learnable with statistical queries, so the model is a strict restriction of PAC learning ([[reyzin2020statistical]], Section 3.1.2).

**What the bounds leave to algorithms outside the model.** The lower bound of the second worked example is the lower half of a [[Computational-statistical gap|computational-statistical gap]]: the source pairs it with an efficient algorithm that attains the same rate, and with a procedure that has no restriction on its running time and needs only linearly many samples, so that the gap between the statistical rate and the statistical-query rate is a power of the dimension whose exponent grows with $k^\star$.

![[Unrestricted estimation recovers a Gaussian single-index model in linearly many samples]]

![[A partial-trace estimator recovers a Gaussian single-index model at the computational threshold]]

The efficient algorithm includes power iterations, which are not statistical queries, so the comparison of its rate with the lower bound is not exact; the source says this makes the fine-grained comparison murky ([[damian2024computational]], Section 7).

**What the bounds say about training.** Where the lower bound is exponential and a gradient method is measured against it, the comparison is a statement about the number of steps the method takes. On small instances of the sparse parity problem, [[Stochastic gradient descent (definition)|stochastic gradient descent]] on a two-layer network solves the task in trials that converged, and the number of steps in those trials is at most $c_0\,d^{\alpha k}$ and at most $10^{5}$, for small architecture-dependent constants $c_0$ and $\alpha$:

![[SGD learns sparse parities on small instances near the statistical-query limit]]

The source presents this scaling as close to the $\Omega(d^{k})$ statistical query limit and as evidence against a random-search account of the training time, whose expected time would be exponential in $d$ rather than a power of $d$ with an exponent proportional to $k$ ([[barak2022hidden]], Section 1 and Section 3.2). The wiki's account of the comparison is on [[Feature learning in deep non-linear networks]].

## Where it stops working

- **A lower bound for one model of computation.** A high statistical query dimension or a hard planted problem says that no algorithm of this kind learns it; it does not say that no algorithm does. Parities are the example the survey gives: they are not efficiently learnable with statistical queries and are PAC-learnable by Gaussian elimination (Section 3.1.2). The escapes are known ones: variants of Gaussian elimination, hashing and bucketing (Section 3.3).
- **The bound is per distribution and per class.** The dimension theorem is stated for one distribution; the survey's distribution-free version takes the maximum of the dimension over the distributions, and the sparse parity bound is for the uniform distribution over the cube. No statement of the wiki computes a dimension for the function class of a trained network: the classes are Boolean function classes and planted laws.
- **Queries are not time.** The bounds count queries and bound their tolerance. An algorithm that asks few queries may still be slow to evaluate them, and the framework says nothing about that cost beyond the requirement that each query be evaluable in polynomial time (Definition 4 of [[reyzin2020statistical]]). The comparison with the number of training steps is a comparison the sources make, not something the bounds prove.
- **Stochastic gradient descent is not in the model as it is run.** The survey states that a noisy variant of stochastic gradient descent can be implemented through the oracle, and that the algorithm itself is technically not a statistical algorithm (Section 3.3, footnote 3). The measured convergence times of [[SGD learns sparse parities on small instances near the statistical-query limit]] are on instances with at most thirty bits and parity degrees at most four, and the source reports that the power-law exponent worsens for larger numbers of bits (Section 3 and Figure 2).
- **The planted-law bound is relative to a framework.** The sample lower bound of [[Statistical-query algorithms need polynomially more samples for a Gaussian single-index model]] is for statistical-query algorithms; the source also proves a low-degree lower bound under the low-degree conjecture (Theorem 3.5 and Corollary 3.6), and states the gap as holding under the statistical-query and low-degree frameworks rather than for every algorithm (Sections 1.3, 6 and 7). The theorem is stated for the recovery problem, but its proof compares the planted model with the null model, so it primarily measures the detection threshold, and the source leaves open whether a detection/estimation gap exists in this setting (Remark 3.3).
- **The link between a bound and a network's training time is a measurement.** The two are compared in the sources and on [[Feature learning in deep non-linear networks]], but no theorem of the wiki says that the number of queries of the bound is the number of steps of a run.

## See also

- [[Statistical query framework]] for the model itself: the oracle, the reductions and the classes of high dimension.
- [[Computational-statistical gaps]] for the comparison of the statistical rate with the efficient rate that these lower bounds set from below.
- [[Sparse parity]] for the model system in which the exponential query bound is stated.