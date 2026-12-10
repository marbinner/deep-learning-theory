---
type: framework
summary: "The model in which a learner asks an oracle for noisy estimates of expectations instead of seeing examples, and the lower bounds on the number of queries that it gives."
home: "[[Frameworks]]"
prerequisites: []
review: draft
---

> [!claim]
> A learner that sees the data only through noisy averages of functions of an example is limited by a dimension of its concept class: a class whose functions are nearly pairwise uncorrelated needs a number of queries that grows with that dimension, however the statistical query algorithm is written.

**Statistical query framework** is the model of learning that Kearns introduced as a framework for algorithms tolerant to noise, and the body of lower bounds that comes with it ([[reyzin2020statistical]], Section 1). It says what a learner can ask about the data. Instead of examples, the learner names a function of an example, with values in $\{-1, 1\}$, and a tolerance, and an oracle answers with an estimate of that function's expectation over the data distribution, within the tolerance. The statements of the framework are of two kinds, and neither is an asymptotic formula for a risk. On one side are reductions: an algorithm that learns with statistical queries can be run on examples, and on examples whose labels are flipped at random, so the model is a language for noise-tolerant algorithms. On the other side are lower bounds: the number of queries that any such learner needs is bounded below by a dimension of the concept class, which is a worst-case bound over the class and the distribution and not a typical-case one. The framework belongs to computational learning theory, and it is the computational side of the [[Computational-statistical gaps|gap between what is learnable and what is learnable efficiently]].

## The idea

The primitive of the model is the query and its answer.

![[Statistical query oracle]]

Two things about the oracle carry the framework. It answers with an expectation, so the answer is a number with an error of at most the tolerance and no further structure; and the learner chooses the function, so the question put to the data is the learner's own. The cost of a learner is measured in the number of queries and in the smallest tolerance it asks for, and the tolerance enters the lower bounds through its square, because estimating an expectation to within $\tau$ from a sample takes of order $1/\tau^2$ examples by Hoeffding's bound, up to the logarithm of the number of queries and of the failure probability (Section 2.1 of [[reyzin2020statistical]]). An algorithm that uses only evaluable queries is therefore simulable from examples, and the framework is a restriction of PAC learning.

The hardness of a concept class in this model is measured by a dimension, not by a capacity such as the VC dimension.

![[Statistical query dimension]]

The definition asks for many functions that are nearly orthogonal under the distribution. The pairwise correlation limits how much one query can say about two of them at once: by the Cauchy–Schwarz inequality, a query correlates with at least $\tau$ in absolute value with at most a fraction of them, so one answer rules out only a fraction, and the learner has to ask again for each group. The dimension turns that remark into a bound.

![[Statistical query dimension bounds the number of queries]]

The consequence is sharp when the dimension is exponential in the input dimension: the number of queries is then exponential too, at any fixed tolerance, while the number of examples that determines the distribution may be polynomial. A concept class can therefore be learnable from examples and not learnable through statistical queries, the separation from PAC learning that the survey records (Sections 3.1.2 and 3.3 of [[reyzin2020statistical]]).

## A worked example

The parity functions are the standard example, and the wiki holds one lower bound for them. The target is a parity over a few of the input bits, chosen at random among all sets of $k$ bits, and the learner sees noiseless examples.

![[Sparse parity needs exponentially many statistical queries]]

The statement is a bound on $Q/\tau^2$, so at a fixed tolerance the number of queries is exponential in the parity degree $k$. It is not a statement about every algorithm: the same note records that noiseless parities are learnable in polynomial time by Gaussian elimination, and that the lower bound is what makes the noisy version conjecturally hard. The survey makes the mechanism of the bound explicit for the class of all parities, which are pairwise orthogonal under the uniform distribution and therefore have the largest possible dimension: the bound of [[Statistical query dimension bounds the number of queries]] then forces exponentially many queries at a tolerance that decays only as a cube root of the dimension (Section 3.1.2 of [[reyzin2020statistical]]).

The two bounds illustrate why the framework is used in the theory of deep learning. [[barak2022hidden]] state the sparse parity bound in order to compare the number of steps that stochastic gradient descent takes on the problem with the number of statistical queries that any such algorithm would need (Section 1). The convergence time that they measured is a statement of its own in the wiki.

![[SGD learns sparse parities on small instances near the statistical-query limit]]

The wiki's account of that comparison is on [[Feature learning in deep non-linear networks]].

## What it has explained

**Why a statistical query algorithm is a noise-tolerant algorithm.** The framework was introduced for noise tolerance, and the reduction runs in the direction that makes it useful: an algorithm that learns with statistical queries can be run on examples whose labels are flipped at a known rate, by correcting each answer for the noise.

![[Statistical query learnability implies learnability under classification noise]]

The proof corrects the average on the part of the sample whose answer depends on the label, and leaves the rest alone. The noise rate must be known and below one half, and the sample size grows as the rate approaches one half.

**Which algorithms the bounds reach.** The survey lists the algorithms that have an implementation through the oracle: gradient descent, expectation–maximization, support vector machines, linear and convex optimization, Markov-chain Monte Carlo, simulated annealing, principal and independent component analysis, naive Bayes, neural network algorithms and $k$-means. It lists the few that have no such implementation: variants of Gaussian elimination, hashing and bucketing (Section 3.3). It is on this list that the framework's reach into deep learning rests, with one qualification that the survey states: stochastic gradient descent is technically not a statistical algorithm, and a noisy variant of it is what the oracle can implement (Section 3.3, footnote 3). [[barak2022hidden]] make the same point for gradient descent on sparse parities: when the accuracy of the gradients is not sufficient, gradient descent suffers the same lower bound, so it is essentially a statistical query algorithm (Appendix A.1). The survey draws the consequence itself: most of the techniques of the field can be implemented with statistical queries, which is what it gives as the explanation of why classes with a high dimension are difficult for current techniques, even with no noise (Section 3.3).

**Where the same argument has been made.** The survey applies the model to optimization and search over distributions, where a statistical dimension replaces the pairwise correlation and gives lower bounds for problems that have no labels, among them the planted clique problem; to evolvability, where learnability with correlational queries is equivalent to evolvability; and to differential privacy and adaptive data analysis, where learnability with statistical queries is equivalent to learnability under local differential privacy, in the sequentially interactive model that the survey names (Section 4).

## Where it stops working

- **A lower bound for one model of computation.** A high statistical query dimension says that no algorithm of this kind learns the class; it does not say that no algorithm does. Parities are the example the survey gives: they are not efficiently learnable with statistical queries and are PAC-learnable by Gaussian elimination (Section 3.1.2).
- **The escapes are known ones.** The algorithms without an analogue are variants of Gaussian elimination, hashing and bucketing (Section 3.3).
- **Stochastic gradient descent is not in the model as it is run.** The survey states that a noisy variant of stochastic gradient descent can be implemented through the oracle, and that the algorithm itself is technically not a statistical algorithm (Section 3.3, footnote 3). The framework's lower bounds are stated for the oracle, and the survey does not apply them to the algorithm as it is trained on a finite sample.
- **Queries are not time.** The bounds count queries and bound their tolerance; an algorithm that asks few queries may still be slow to evaluate them, and the framework says nothing about that cost beyond the requirement that each query be evaluable in polynomial time (Definition 4).
- **A worst case over classes and distributions.** The dimension is a maximum over the concept class and, for the distribution-free form, over the distributions. It is a property of a class, and no statement of the wiki here computes it for the function class of a trained network: the statements are about concept classes of Boolean functions.
- **The bound is per distribution.** The theorem of this page is stated for one distribution; the survey's distribution-free version takes the maximum of the dimension over the distributions, and no statement of the wiki does that for a class of networks.

## See also

- [[Computational-statistical gaps]] for the problems in which efficient algorithms need more samples than the information-theoretic bound allows.
- [[Statistical learning theory]] for the capacity measures and uniform convergence that the framework is set against.
- [[Sparse parity]] for the model system in which the wiki's lower bound is stated.
- [[Feature learning in deep non-linear networks]] for the comparison of stochastic gradient descent with the statistical query limit.