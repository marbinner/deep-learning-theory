---
type: concept
summary: "Tight bounds on the VC dimension of piecewise linear networks in terms of their parameters, layers and units."
home: "[[Expressivity]]"
prerequisites: ["[[VC dimension (definition)]]"]
frameworks: ["[[Statistical learning theory]]"]
models: []
architectures: []
explains: []
status: partial
review: draft
---

> [!claim]
> For large enough $p$ and $L$ with $p > C L$, the largest VC dimension of a piecewise linear network with $p$ parameters and $L$ layers lies between a constant times $p L \log(p/L)$ and a constant times $p L \log p$, and for ReLU networks in terms of the number $U$ of computation units it is of order $p U$.

**VC dimension of neural networks** is the largest number of inputs on which the class of functions a network computes can realize every binary labelling. It is the classical capacity measure of [[Statistical learning theory|statistical learning theory]]: it characterizes uniform convergence of misclassification frequencies to probabilities and asymptotically determines the sample complexity of PAC learning ([[bartlett2019nearly]], Section 1). For a single halfspace in $\mathbb{R}^d$ it is exactly $d+1$ ([[cullina2018pac]]); for a network that composes many halfspaces, the question is how the number grows with the parameters and with the depth. [[bartlett2019nearly]] prove that a piecewise linear network with $p$ parameters and $L$ layers has VC dimension at most a constant times $p L \log p$, that some ReLU networks of the same size have VC dimension at least a constant times $p L \log(p/L)$, and that for ReLU networks the largest value is of order $p U$ in the number $U$ of computation units.

![[VC dimension (definition)]]

## Intuition

The definition counts labellings, not functions: a finite set of inputs is shattered when the network can produce every binary labelling of it ([[VC dimension (definition)]]). For a network with $p$ parameters, the class is a family of functions parametrized by $p$ real numbers, and the VC dimension asks how many independent binary choices that family can encode. [[bartlett2019nearly]] turn this into a counting problem in the parameter space. A unit is affine in the outputs of earlier units until its input crosses a breakpoint of the activation, so the parameter space splits into regions on which each unit's input is a fixed polynomial of the parameters. Within a region the output on those inputs is a polynomial, and a bound on the number of sign patterns that polynomials of bounded degree can take bounds the number of labellings; multiplying the bounds layer by layer gives the upper bound.

Depth enters through that product. The source's bound is a product over the layers, weighted by the number of parameters up to each layer, so a network that concentrates its parameters near the input has the larger effective depth and the larger bound ([[bartlett2019nearly]], Remark 7). The lower bound is a construction rather than a counting argument: the network selects one of several binary numbers and reads out one of its bits, with the digits chosen to encode an arbitrary labelling of a set of inputs. Reading a block of bits at a time, rather than one bit, is what adds the logarithm ([[bartlett2019nearly]], Section 2).

The quantity is distribution-free. It is a property of the class of functions alone, so it puts no condition on the distribution of the inputs, on the target, on the initialization, on the loss or on the algorithm that finds the parameters ([[bartlett2019nearly]], Section 1). The source uses it as the capacity measure through which it asks what the generalization guarantees of these networks are ([[bartlett2019nearly]], Section 1).

## The smallest model that shows it

The smallest model of the page is a single halfspace, one threshold unit with no hidden layer. Its VC dimension equals its number of parameters, $d+1$ ([[cullina2018pac]]).

![[The VC dimension of separating hyperplanes is the input dimension plus one]]

A halfspace in $\mathbb{R}^d$ has $d$ weights and a threshold, so $p = d + 1$ parameters, and it shatters $d+1$ points, while no set of $d+2$ points is shattered ([[cullina2018pac]], Section 4). A network with a hidden layer replaces the single halfspace by a composition of them, and the general bounds say how the number grows under that replacement ([[bartlett2019nearly]]).

## Formal statement

[[bartlett2019nearly]] prove the bounds for the class of the following definition.

![[Piecewise linear network (definition)]]

The bounds come in three forms, all proved by [[bartlett2019nearly]]: two in terms of the parameters and the layers, which match up to a logarithm, and one in terms of the number of computation units (Section 1.1).

![[VC dimension of piecewise linear networks is at most order p L log p]]

The upper bound is worst case over architectures with $p$ parameters and $L$ layers. In the source's Theorem 6 the bound is a product over the layers, in terms of the effective depth, the parameters and the number of units; for a piecewise linear activation it is at most a constant times the effective depth times the number of parameters times the logarithm of the number of units, and since the effective depth is at most $L$ and the number of units is at most the number of parameters, this is $O(p L \log p)$ ([[bartlett2019nearly]], Section 1.1).

![[Some ReLU networks have VC dimension of order p L log p over L]]

The lower bound shows that the depth cannot be removed from the upper bound: at a fixed number of parameters, a deeper network has a larger VC dimension in the worst case. Read together, the two bounds say that the largest VC dimension of a piecewise linear network with $p$ parameters and $L$ layers is between a constant times $p L \log(p/L)$ and a constant times $p L \log p$. The source states that when $L$ is much smaller than $p^{0.99}$ the two bounds are of the same order, and that the range in which they are not asymptotically tight is the narrow one $p^{0.99} \ll L \ll p$, where they differ only in the logarithmic factor ([[bartlett2019nearly]], Section 1.1).

The third form replaces the layers by the number of computation units and is tight ([[bartlett2019nearly]], Section 1.1).

![[VC dimension of ReLU networks is of order p U]]

The source presents this bound as an improvement of the earlier $O(p^2)$ upper bound of Goldberg and Jerrum (1995) to a tight bound ([[bartlett2019nearly]], Section 1.1). The bounds also hold for the pseudodimension, because for a fixed network architecture the pseudodimension equals the VC dimension ([[bartlett2019nearly]], Section 1).

## Evidence and limits

The theorems are about classes of functions, not about training. They say that a class of networks of a given size can shatter at most so many inputs; they do not say which functions a training algorithm finds, and their statements put no condition on the data, the target, the initialization, the loss or the optimizer ([[bartlett2019nearly]], Section 1).

The upper bound is worst case over architectures. Its proof counts regions of the parameter space, and the bound depends on where the parameters sit: it is larger when they are concentrated near the input, as the effective depth is then larger ([[bartlett2019nearly]], Remark 7). The lower bound is an existence statement: for each pair of sizes it exhibits one architecture, and it does not say that every network of that size has the large VC dimension ([[bartlett2019nearly]], Theorem 3).

The setting is a feed-forward network in which each edge has its own weight ([[bartlett2019nearly]], Section 1.3). A network with shared weights, such as a convolutional one, is outside the definition, and so is a recurrent network, whose graph is not acyclic.

[[zhang2017understanding]] randomize only the labels, leaving the model, its size, hyperparameters and optimizer unchanged, and report that this rules out the VC dimension, along with Rademacher complexity and uniform stability, as an explanation of generalization (Section 1.1). The bounds above are bounds on the class of functions a network computes, not on the functions that a training run returns.

## Relation to other ideas

- [[Memorization capacity]] is the finite-sample question next to this one: how many parameters a network needs to fit a given sample, rather than how many inputs it can shatter ([[zhang2017understanding]]).
- [[Generalization puzzle]] collects the experiments of [[zhang2017understanding]] that rule out the VC dimension, along with the other classical complexity measures, as an explanation of why large networks generalize.
- [[Uniform convergence]] and [[Rademacher complexity]] are the other classical complexity measures. The VC dimension is the one that gives uniform convergence for binary classification, and the bounds on this page are stated for the sign of a network's output, which makes the class one of binary classifiers ([[bartlett2019nearly]], Section 1).
- [[Linear regions of ReLU networks]] counts the pieces of the function a ReLU network computes; the upper bound here counts sign patterns of the output over the parameter space ([[bartlett2019nearly]], Section 4).
- [[Perceptron]] is the model of a single threshold unit, the case in which the VC dimension is exactly $d+1$ ([[cullina2018pac]]).
- [[Depth separation]] shows that depth changes what a network can represent; the bounds on this page show that at a fixed number of parameters it also changes the largest VC dimension ([[bartlett2019nearly]], Section 1.1).
- [[Statistical learning theory]] is the framework in which the VC dimension is defined and in which its uniform-convergence consequence is stated ([[bartlett2019nearly]], Section 1).