---
type: framework
summary: "A framework that compares the sample size a problem needs statistically with the sample size that every algorithm of a restricted class needs, and proves the difference inside that class or under a conjecture."
home: "[[Frameworks]]"
prerequisites: ["[[Statistical learning theory]]", "[[High-dimensional asymptotics]]"]
models: ["[[Single-index models]]"]
review: draft
---

> [!claim]
> Some learning problems need few samples to solve at all and many more to solve efficiently, and a **computational-statistical gap** is the comparison of those two sample sizes, proved inside a class of algorithms, such as [[Statistical query algorithm (definition)|statistical queries]] or low-degree polynomials, or under a conjecture about computation.

**Computational-statistical gaps** are differences between two sample complexities of one estimation problem. The first is the number of samples that suffices for some procedure with no limit on its running time; the second is the number that any algorithm of a restricted class needs. The framework produces a lower bound inside the class, an upper bound outside it, and sometimes an efficient algorithm that meets the lower bound, so that the two rates can be compared as functions of the dimension. Its statements are therefore always relative to a class of computation, or conditional on a conjecture, and never a proof that a problem is hard for every polynomial-time algorithm. The two settings this page works through are sparse parities, where a statistical-query lower bound is exponential in the number of relevant bits, and Gaussian single-index models, where the exponent of the model sets a rate that a matching algorithm attains.

## The idea

### Two sample sizes and a class of computation

The framework needs three things before it can state anything. The first is the statistical sample complexity: how many samples a procedure needs when nothing restricts its running time. The second is a class of computation inside which a lower bound can be proved. The class this page treats in detail is the statistical-query model, in which the learner never sees an example but asks an oracle for the expectation of a bounded function of an example, within a tolerance.

![[Statistical query algorithm (definition)]]

The third is a lower bound in that class, and it is what turns a comparison of statistics into a statement about computation. A lower bound alone does not fix the difficulty of the problem: it says nothing about an algorithm outside the class, and an algorithm inside the class may meet the bound or fall short of it. The framework is at its sharpest when an efficient algorithm meets the bound, and it is then a threshold rather than an inequality.

### The property the comparison defines

When the two rates differ by a polynomial factor in the dimension, the problem has the property that names the framework.

![[Computational-statistical gap]]

The property is not a single theorem but a relation between three statements: a procedure with no restriction on computation, a lower bound inside a class, and, when the framework is sharp, an algorithm that attains the bound. The page works the relation out twice, first on a discrete problem where the lower bound is exponential, then on a continuous one where an efficient algorithm meets it.

## A worked example

### Sparse parities

The smallest example has no continuous distribution at all: the label is the parity of a set of bits, and the learner must find the set.

![[Sparse parity (definition)]]

Statistically the problem is easy: a number of samples that grows with the number of relevant bits times the logarithm of the number of bits suffices to identify the set. Every statistical-query algorithm, however, needs a number of queries that is exponential in the number of relevant bits at a fixed tolerance.

![[Sparse parity needs exponentially many statistical queries]]

The bound is a statement about statistical queries, not about all algorithms: in the noiseless case Gaussian elimination recovers the set in polynomial time, outside the model. The query bound grows as a power whose exponent is the number of relevant bits, while the number of samples that suffices grows only linearly in the number of relevant bits and logarithmically in the number of bits, and that is the gap the example exhibits.

The empirical side of the same example is that stochastic gradient descent on a small network needs a number of steps that grows with the number of relevant bits, close to the statistical-query limit, rather than the time of a search over subsets.

![[SGD learns sparse parities on small instances near the statistical-query limit]]

The finding is on instances with at most thirty bits and parities of at most four bits, and it reports a power law in the number of steps whose exponent is small but positive; it is not a theorem that gradient descent solves the problem at those sizes, and the source leaves the extension of its theory to small batches and to all the architectures and losses of its experiments open ([[barak2022hidden]], Section 6).

### Gaussian single-index models

The continuous example is a regression problem in which the label depends on the input only through one unknown direction.

![[Gaussian single-index model (definition)]]

In this model the rate is set by one number, its generative exponent, which is read from the conditional Hermite moments of the projection given the label.

![[Generative exponent]]

The three rates line up with the exponent. The statistical rate is linear in the dimension.

![[Unrestricted estimation recovers a Gaussian single-index model in linearly many samples]]

The statistical-query rate is the dimension to the power half the exponent.

![[Statistical-query algorithms need polynomially more samples for a Gaussian single-index model]]

And the partial-trace algorithm attains that rate.

![[A partial-trace estimator recovers a Gaussian single-index model at the computational threshold]]

The gap is therefore not a single number but a family: as the exponent grows, the polynomial that separates the two rates grows with it.

![[Gaussian single-index models have a computational-statistical gap]]

The computational rate is the dimension to the power half the exponent, up to the linear rate, so an exponent of at most two leaves it at most linear in the dimension, and an exponent above two separates it from the statistical rate by a power of the dimension ([[damian2024computational]], Section 6). The source constructs, for every $k$, a smooth link function whose model has exponent $k$, so no value of the exponent is excluded a priori (Section 5).

## What it has explained

**A precise sense in which a problem can be statistically easy and computationally hard.** The definition of the gap makes the two sample sizes separate objects, and each of the results above is a statement about one of them. In the single-index setting the separation is the whole content of the corollary: the unrestricted procedure needs a number of samples linear in the dimension, and the restricted class needs a power of it ([[damian2024computational]], Section 6).

**Which models are hard.** The generative exponent turns the question "is this single-index model efficiently learnable?" into the value of one number. The source shows that the exponent is at most the information exponent of the conditional mean, because a vanishing conditional Hermite moment implies a vanishing coefficient of the conditional mean, and that it is the smallest information exponent over transformations of the label (Section 2 and Proposition 2.6). This is what lets the framework cover a family of inference problems — linear recovery, phase retrieval, generalized linear models, non-Gaussian component analysis and variants of tensor PCA — with one parameter (Section 1.1).

**Where the difficulty of parities sits.** The statistical-query bound for sparse parities is exponential in the number of relevant bits, while the number of samples that suffices is not, and the empirical finding is that stochastic gradient descent follows a power law in the number of steps whose exponent is small, close to that bound ([[barak2022hidden]], Section 3.1). The source uses this to argue that the hardness of the problem is computational rather than statistical, and it leaves a theory for small batches and for all the architectures of its experiments open (Section 6).

**A trade-off between samples and computation.** The lower bounds are not a single threshold: with more queries, or a polynomial of higher degree, fewer samples are needed, and the source states the trade-off for both the statistical-query and the low-degree bounds ([[damian2024computational]], Section 3.4). The framework therefore describes a curve of achievable pairs of sample size and computational budget, not only one number.

## Where it stops working

**The bound is for a class, not for all algorithms.** A statistical-query lower bound says nothing about an algorithm that uses the data in another way. The parity example is the clearest case: noiseless parities are learnable in polynomial time by Gaussian elimination, which is not a statistical-query algorithm ([[barak2022hidden]], Section 2). The source of the single-index results notes the same limitation for link functions with periodic structure, which lattice-based algorithms can exploit ([[damian2024computational]], Section 3.4).

**The upper and lower bounds are not always in the same class.** The partial-trace algorithm includes power iterations, which are not statistical queries, so the comparison between the algorithm and the statistical-query bound is not exact even when the rates agree ([[damian2024computational]], Section 7). The source says that this makes the fine-grained comparison between the two bounds murky.

**The low-degree bounds are conditional.** The second lower bound in the single-index paper is for low-degree polynomials, under the low-degree conjecture, which says that low-degree polynomials are a proxy for polynomial-time algorithms; it is not an unconditional lower bound, and it concerns the detection problem rather than recovery (Section 3.3 and Section 7).

**The gap is a comparison of rates, about a model.** Every statement above is a rate in the dimension, with constants that the theorems do not make explicit, and the settings are a sparse-parity distribution and a Gaussian single-index model. The efficient algorithm of the single-index results is a partial-trace estimator, not gradient descent (Section 4), and the evidence that gradient descent learns parities is empirical and on small instances (Section 3.1).

**The other route to hardness is not covered here.** Computational difficulty can also be established by a reduction from a problem believed to be hard, which the source of the single-index results names as the alternative to restricting the class of algorithms ([[damian2024computational]], Section 1.1). This page describes the restricted-class route; a reduction proves nothing about statistical queries, and a statistical-query bound proves nothing about a reduction.
