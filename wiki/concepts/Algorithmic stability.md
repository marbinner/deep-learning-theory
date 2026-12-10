---
type: concept
summary: "An algorithm whose output changes little when one training example changes generalizes, a route to generalization bounds that does not count the capacity of a function class."
home: "[[Generalization]]"
prerequisites: ["[[Generalization gap (definition)]]", "[[Stochastic gradient descent (definition)]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A learning algorithm whose output changes little when one training example is replaced has a small generalization gap, and stochastic gradient descent has that property when the number of steps and the step sizes are kept small.

**Algorithmic stability** is a property of a learning algorithm rather than of the class of functions it can return: it says that replacing one training example changes the loss of the output on any example by at most a small amount. It gives a route to generalization bounds that never counts the capacity of a hypothesis class: the empirical risk is an average of $n$ terms, each of which moves by at most the stability parameter when its own example changes, so the expected difference between the empirical risk and the risk is bounded by that parameter. The notion is due to Bousquet and Elisseeff, as [[hardt2016train]] says, and that paper showed that stochastic gradient descent is stable when it is stopped early and its step sizes are small, which turns training time into a bound on the generalization gap. The page sets out the definition, the theorem that connects stability to generalization, the stability bounds for stochastic gradient descent, and what these bounds do and do not explain about networks.

## Intuition

Consider two training samples that differ in one example, and run the same algorithm on both. If the two outputs predict almost the same on every input, then the algorithm cannot have used the one example that differs to change what it has learned very much. That is the stability property. It is attractive because it does not mention the number of parameters: a model with far more parameters than examples can be stable if its training procedure does not let any one example move the output far.

The connection to generalization is a symmetrization. The empirical risk on a sample $S$ is the average of the losses on its own examples. Replace the $i$-th example of $S$ by a fresh example drawn from $\mathcal{D}$. By symmetry, the average loss of the output trained on the modified sample at that fresh example has the same expectation as the empirical risk of the output trained on $S$. The difference between the expected empirical risk and the risk is therefore an average over $i$ of the change in loss caused by replacing one example, and each of those changes is at most the stability parameter by definition; this is the proof of [[Uniform stability bounds the expected generalization gap]].

For [[Stochastic gradient descent (definition)|stochastic gradient descent]] the property is a statement about training time. At a step where the two runs select the same example, their parameters move apart or together according to the curvature of the loss; at a step where they select different examples, the difference grows by at most twice the step size times the bound on the gradient, and that happens with probability $1/n$ at each step. A convex loss does not let the two runs move apart, so what accumulates is the sum of the step sizes times $1/n$, and it can be made small by stopping early. A non-convex loss expands the difference instead, and there the argument uses a different fact: before the example that differs has been selected at all, the two runs are identical, and for the first $t$ steps the probability that it has been selected is at most $t/n$. The bound is small only while the number of steps is not too large. The argument is that of [[hardt2016train]], Sections 3.1 and 3.5.

## The smallest model that shows it

The smallest setting in which the mechanism can be seen is a model with one trainable parameter and a convex loss, trained by stochastic gradient descent on a sample of $n$ examples with a constant step size. Every step is a move of size at most the step size times the bound on the gradient; the two runs use different examples with probability $1/n$ at each step, and otherwise convexity guarantees that the step does not increase the distance between the parameters of the two runs. Summing what accumulates over the steps gives the bound of [[Stochastic gradient descent is uniformly stable for convex losses]] in this special case, and it is the case a reader should keep in mind: stability is bought by a small step size and a small number of steps, not by a small model.

In a non-convex model the same computation fails, because a gradient step can push two nearby parameter vectors apart. What replaces convexity is the randomness of the order in which examples are visited: an example that is different in the two runs is unlikely to be visited early, and by the time it is visited the step sizes have decayed. [[Stochastic gradient descent is uniformly stable for smooth non-convex losses when its steps decay]] makes this precise, and it is the case that covers training a neural network for several epochs.

## Formal statement

The definition fixes a number for every algorithm and every sample size: the smallest bound on the expected change in the loss when one training example is replaced.

![[Uniform stability parameter]]

An algorithm is then uniformly stable when that number is at most a given bound, which is the condition the theorems below hold under.

![[Uniform stability]]

The first theorem is the reason stability is interesting: it turns any uniform stability bound into a bound on the expected generalization gap, for any data distribution and any model.

![[Uniform stability bounds the expected generalization gap]]

Two stability bounds for stochastic gradient descent follow. The first is for convex losses and pays for every step that is taken.

![[Stochastic gradient descent is uniformly stable for convex losses]]

The second is for smooth non-convex losses and needs the step sizes to decay; it is the one that applies to the non-convex objectives of neural networks, at the price of a stability parameter that grows with the number of steps as a power below one.

![[Stochastic gradient descent is uniformly stable for smooth non-convex losses when its steps decay]]

## Evidence and limits

The experiments test the bounds against training time and step size. [[hardt2016train]] train pairs of models on samples that differ in one example and measure both the distance between their parameters and their generalization error, on convolutional networks for CIFAR-10, MNIST and ImageNet and on an LSTM for a language-modelling task.

![[Training time controls the generalization error of stochastic gradient descent]]

The experiments of [[hardt2016train]] report that halving the step size roughly halves the generalization error, that the parameter distance grows sub-linearly where the proof gives an exponential bound, and that the two quantities often move in tandem; the paper reads the sub-linear growth as its bounds being pessimistic.

The limits are as important as the bounds. Every bound above is in expectation over the sample and over the randomness of the algorithm; a bound that holds with high probability needs more. [[hardt2016train]] say in their Section 7 that the standard techniques of Bousquet and Elisseeff need a stability parameter of order $1/n$ for such a bound, and that the high-probability case for stochastic gradient descent is left open. The non-convex bound needs the step sizes to decay, the loss to take values in the unit interval and the loss to be Lipschitz with a Lipschitz gradient; it says nothing about a network whose loss fails those conditions, and [[hardt2016train]] report that gradient descent, as opposed to stochastic gradient descent, is not uniformly stable on a non-convex objective because it has no burn-in period.

There is a further limit that the bounds make visible. They grow with the number of steps and with the sum of the step sizes, so they say that a model trained briefly generalizes, not that a model trained to convergence does. [[zhang2017understanding]] put the point sharply: uniform stability is a property of the algorithm alone and does not depend on the labeling of the training data, so it cannot distinguish the models trained on true labels from the models trained on random labels, which have a high generalization error; the paper adds that its experiments show neural networks are not uniformly stable for many passes over the data, and that a weaker notion of stability is necessary. [[Uniform convergence]] sets out the same constraint for capacity measures.

## Relation to other ideas

Algorithmic stability is one of the classical routes from a learning algorithm to a generalization bound, and its neighbours on the hub [[Generalization]] are the other routes and the phenomena that constrain them.

- [[Uniform convergence]] bounds the gap over a whole function class at once; a stability bound is about one algorithm, and its conditions are on that algorithm and on the loss, not on the richness of the class.
- [[Rademacher complexity]] is the data-dependent capacity measure of the uniform-convergence route; a stability bound uses no capacity measure at all and depends instead on the sensitivity of the algorithm.
- [[PAC-Bayes bounds]] and [[Information-theoretic generalization bounds]] are the other bounds that are about the algorithm rather than the class; the first is for randomized predictors, and the second is in terms of the information the output carries about the sample. Stability is a third property of the algorithm, and one that a stability bound turns into a bound on the expected gap.
- [[Implicit bias of gradient descent]] is the complementary statement about the algorithm: stability says the output does not depend much on one example, and implicit bias says which of the many fitting solutions the algorithm reaches.
- [[Memorization of random labels]] is the phenomenon that limits what stability can explain: [[zhang2017understanding]] observes that uniform stability does not depend on the labeling, so it cannot separate the models trained on true labels from those trained on random labels.
- [[Overparameterization]] and [[Interpolation]] describe the regime in which the classical capacity bounds are vacuous; the stability bounds of [[hardt2016train]] do not count parameters.
- [[Edge of stability]] is about the step size at which training stops decreasing the objective; it is the other side of the step-size threshold that the convex stability bound requires.

What is open is the gap between the bounds and the practice they are meant to explain: a bound that grows with training time does not explain networks that are trained for long, and a high-probability bound under weaker stability is not available for stochastic gradient descent in the non-convex case. [[hardt2016train]] name both in their Section 7.