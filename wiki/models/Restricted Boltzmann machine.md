---
type: model
summary: "An energy-based model on a bipartite graph of visible and hidden units."
home: "[[Model systems]]"
prerequisites: []
frameworks: []
explains: []
review: draft
---

> [!claim]
> A restricted Boltzmann machine is a probability model of binary visible and hidden units in which the only interactions are between the two layers, so that each layer is conditionally independent given the other and a Gibbs step updates a whole layer at once. It is a universal approximator of distributions on its visible units once its number of hidden units is exponential in the number of visible units, and it is not one with few hidden units: the model with three visible and two hidden units already misses distributions on the three visible units.

The **restricted Boltzmann machine** (RBM) is a latent-variable model of binary units: a layer of visible units whose distribution is modelled, and a layer of hidden units that are never observed, with an interaction between every visible and every hidden unit and none within a layer. It was introduced in the context of harmony theory and of unsupervised two-layer networks, and it played a key role in the development of the greedy layer-wise learning algorithms for deep layered architectures ([[montufar2018restricted]], Section 1). Its theory is a case study in what makes a latent-variable model tractable: the conditional distributions of one layer given the other factorize, which gives sampling and training their form, while the marginal distribution over the visible units does not factorize and its partition function is a sum over exponentially many states. The survey of [[montufar2018restricted]] is the main source of this page; it reviews the geometry of the set of representable distributions, and the results below are its statements.

## Definition

![[Restricted Boltzmann machine (definition)]]

The definition is the model: the interactions are the entries of the matrix $A$, the visible units have biases $a$, the hidden units biases $c$, and every joint state $(x,h)$ has an energy that is linear in the products $x_i h_j$. The joint distribution is an exponential family with sufficient statistics $x_i h_j$, $x_i$ and $h_j$, while the distribution of the visible units alone is its marginal over the hidden layer, a linear projection of that family, and is not an exponential family in general ([[montufar2018restricted]], Sections 2, 3 and 5). The model has $(d+1)(m+1)-1$ parameters: the $d m$ entries of the matrix $A$ and the $d$ and $m$ biases.

The model is called restricted because the interaction graph is bipartite: there is no edge between two visible units and none between two hidden units ([[montufar2018restricted]], Section 3). This is what makes the two conditional distributions factorize over the units of their layer, and it is the reason a Gibbs step can update a whole layer in parallel. In an unrestricted Boltzmann machine every pair of units may interact, and no such factorization holds.

## Why theory uses it

**One layer at a time is tractable.** Given the visible units, the hidden units are independent, and given the hidden units the visible units are independent; the probability that a hidden unit is on is a logistic function of its bias and the weighted sum of the visible state, and symmetrically for a visible unit ([[montufar2018restricted]], Section 2, Eq. (2), and Section 3). Gibbs sampling therefore alternates between two parallel updates, one for each layer, rather than updating one unit at a time as in a general Boltzmann machine.

**The likelihood gradient separates what is easy from what is hard.** For the exponential family of the joint states, the gradient of the log-likelihood of a sample is the difference of two expectations of the sufficient statistics, one over the data and one over the model ([[montufar2018restricted]], Section 4, Eq. (17)). The first is an average over the training sample and costs of order $n d m$ operations for $n$ examples; the second needs the model distribution, whose partition function sums over the $2^d$ visible states and the $2^m$ hidden states. The difficulty of training an RBM is therefore located in one place, the partition function, and the algorithms for it are approximations to that second term.

**The set of representable distributions has a geometry that can be studied.** The model can be written as an entrywise product of $m$ terms, each a mixture of two product distributions over the visible units, or equivalently as the set of log-probabilities computed by a sum of $m$ soft-plus units and one linear unit ([[montufar2018restricted]], Section 3, Eqs. (6) and (12)). This makes the model a polynomial image of its parameters, and its dimension, its boundary and its constraints can be studied with algebraic geometry. The dimension is the first such quantity:

![[The RBM model has the dimension of its parameter count]]

The dimension is the smaller of the dimension of the whole simplex and the number of parameters, so the model has as many degrees of freedom as its parameters allow until it fills the simplex. When the number of parameters is at most $2^d - 1$, almost every distribution in the model is represented by only finitely many parameter choices ([[montufar2018restricted]], Section 5). In models with hidden variables the parametrization can be singular: the survey notes that the Fisher matrix is not always full rank, and points to singular learning theory for the effects of that ([[montufar2018restricted]], Section 4).

## What it reproduces

**Every distribution on the visible units, with enough hidden units.** The model is a universal approximator of distributions on its visible layer, and the number of hidden units that suffices is no more than the bound below, which is exponential in the number of visible units.

![[Every distribution on the visible layer is approximated by an RBM with enough hidden units]]

The bound is sufficient; the necessary number is at least $2^{d}/(d+1)-1$ by parameter counting, and the two bounds leave a logarithmic gap for large $d$ ([[montufar2018restricted]], Section 6). The exact minimum is known for two visible units, where one hidden unit suffices, and for three, where three suffice; for four visible units it lies between three and six ([[montufar2018restricted]], Section 6 and Section 9).

**Not every distribution with few hidden units.** Two hidden units on three visible units are already not enough:

![[The RBM with three visible and two hidden units is not a universal approximator]]

So the model with three visible and two hidden units is not universal, although the bound above says that three hidden units suffice for three visible units. The survey reports the exact semi-algebraic description of this model, as a union of six sets each given by two determinant inequalities, and deduces from it that the model is the mixture model of three product distributions and has no distribution with four modes ([[montufar2018restricted]], Theorem 8.1 and Section 8).

**A quantitative bound on the approximation error.** Beyond whether a distribution can be approximated at all, the worst error falls with the number of hidden units:

![[The worst-case divergence to an RBM model falls with the number of hidden units]]

The bound is on the worst target and not on a typical one, and the survey notes that the average divergence over targets drawn from a Dirichlet distribution is much lower than the maximum ([[montufar2018restricted]], Section 7). It is tight for the model with three visible and two hidden units, where the maximum divergence is $\frac{1}{2}\log 2$ ([[montufar2018restricted]], Theorem 7.3).

## What it leaves out

- **The partition function is intractable at the sizes in use.** The model is tractable to define and to sample from one layer at a time, but computing its partition function and the model expectation in the gradient requires exponentially many operations: the matrix of joint probabilities has $2^m$ rows and $2^d$ columns, and the survey says that this calculation is possible for small models but quickly becomes intractable, while the visible and hidden units in applications may number in the hundreds or thousands ([[montufar2018restricted]], Section 4).
- **Contrastive divergence is an approximation, not the gradient.** The standard learning algorithm replaces the model expectation by the expectation after a short Gibbs chain started from the data; the survey calls it an approximation to the maximum likelihood gradient, says that its bias has been studied theoretically, and notes that it remains tractable for thousands of units ([[montufar2018restricted]], Section 4). None of the results on this page is about the parameters that this algorithm reaches.
- **Training has no guarantee of finding the best parameters.** The log-likelihood of a model with hidden units is in general non-concave, and gradient methods, contrastive divergence and EM may only reach critical points or locally optimal solutions ([[montufar2018restricted]], Section 4). The number of local and global optimizers is an open problem in the survey (Section 9).
- **The theory is about representable distributions, not learned ones.** Every result above describes what the model can represent with the best choice of its parameters. A universal approximator with the bound's number of hidden units is a statement about the model, not about what training finds with a finite sample, and the bounds on the divergence are worst-case bounds over all targets.
- **The number of hidden units is not settled.** The exact smallest number of hidden units for which the model is a universal approximator is known for two and for three visible units; for four it lies between three and six, and the survey lists it as an open problem ([[montufar2018restricted]], Section 9).
- **It is one layer, and it has no labels.** The model is a model of the distribution of its visible units alone; the survey lists conditional RBMs, with the visible units split into inputs and outputs, and deep belief networks and deep Boltzmann machines, with several layers, as separate generalizations ([[montufar2018restricted]], Section 3). The results on this page are about a single RBM and say nothing about a stack of them or about a supervised task.