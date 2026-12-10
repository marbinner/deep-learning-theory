---
type: concept
summary: "Confident correct predictions on the training set as a route to generalization: a bound on the error of a classifier in terms of its margin risk and a measure of the class that shrinks with the margin."
home: "[[Generalization]]"
prerequisites: ["[[Uniform convergence]]", "[[Linear predictor]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A margin bound bounds the error on new examples by the fraction of the training examples whose margin is below a threshold, plus a measure of the class at that threshold: a bound that is useful for a network is one whose measure of the class shrinks as the margin grows, and [[bartlett2017spectrally]] gives one whose leading term scales with the product of the spectral norms of the weight matrices divided by the margin.

**Margin theory** is the family of generalization bounds that measure a classifier not by how many examples it gets wrong but by how much it gets them wrong by, and that turn that into a bound on the error on new examples. It is the classical route from capacity to generalization for classification. The quantity it bounds by — the margin — is the same quantity that [[Max-margin bias on separable data]] says an algorithm converges to maximize; that the two meet at the quantity and not at the conclusion is this page's reading, and the source is explicit that what is missing is an analysis showing that training returns large-margin predictors. This page defines the quantity, states the bounds that the wiki holds for it, and says what they do and do not show about networks.

## Intuition

![[Margin (definition)]]

Take a [[Linear predictor|linear predictor]] $w^\top x$ and labels in $\{-1, 1\}$. The example $(x_i, y_i)$ is classified correctly when $y_i w^\top x_i > 0$, and the number $y_i w^\top x_i$ says how correct it is: it is the distance of the input from the separating hyperplane $\{x : w^\top x = 0\}$, measured in units of the norm of the weight vector. Two classifiers with the same training error can therefore be very different: one puts every example just past the hyperplane, the other puts every example far from it.

A bound that counts only the errors cannot tell those two apart, because it sees the same fraction of mistakes. A bound that sees the margins can: it bounds the error on new examples by the fraction of the training examples whose margin is below a threshold $\vartheta$, plus a term that measures how large the class is at that threshold and shrinks as $\vartheta$ grows. The threshold is the reader's choice, and the trade-off is the content of the bound: a large $\vartheta$ makes the first term small only if the classifier really does have large margins, and makes the second term small because fewer functions in the class can achieve them.

The second term is where the network case is hard. For a linear predictor the class at a given norm is small enough to measure; for a network the class of all weight matrices is enormous, and what has to be found is a measure of it that is sensitive to the magnitudes of the weights and not to their number.

## The smallest model that shows it

The smallest case is a linear predictor and two classes, in which both terms can be written down. Let the labels be $y_i \in \{-1, 1\}$, let the inputs have norm at most one, and let the predictor be $w^\top x$ with $\lVert w \rVert \le 1$; this is the setting of [[Inputs of norm at most one and a separating vector of norm at most one]], which the bound below does not need and which only makes the second term a constant. The bound of [[A margin bound controls the error of a linear predictor by the fraction of the training examples it gets wrong with a small margin]] holds at every threshold $\vartheta > 0$: the probability that a new example is classified wrongly is at most the fraction of the training examples with margin below $\vartheta$, plus a term of order $\sqrt{d/n}$.

Two limits of that bound say what the margin buys. With $\vartheta$ small the first term counts only the examples that are badly wrong and the second is the whole complexity of the class, which for a linear predictor of norm at most one is of order $\sqrt{d/n}$: this is the plain bound of [[Uniform convergence]], and it does not use the margin at all. With $\vartheta$ large the second term is unchanged, because the norm constraint already fixes the class, and the first term grows until it counts everything. The margin helps only when the class is *bigger* than the norm constraint fixes, which is the case for a network: there the complexity term carries the margin in its denominator, and a classifier with wide margins sits in a smaller part of the class.

That is what the two bounds below do. [[A norm-constrained network class shatters exponentially many points with unit margin]] shows what happens when the measure of the class does not see the margin: when $1/\mathsf{p} + 1/\mathsf{q} < 1$ and the depth is at least three, a set of $2^d$ points can be shattered with unit margin by a network whose group-norm bound is as small as one likes, by using enough hidden units, so a bound whose complexity term does not shrink with the margin is vacuous on such a class. [[A spectral-norm bound controls the margin error of a network]] is the bound whose complexity term does shrink: its leading term scales with the product of the spectral norms of the weight matrices divided by the margin.

## Formal statement

The quantity that the bounds are stated in is the margin.

![[Margin (definition)]]

The bound for a linear predictor, at every threshold:

![[A margin bound controls the error of a linear predictor by the fraction of the training examples it gets wrong with a small margin]]

The two bounds for a network class constrained by a norm of its weights. The first is the upper bound on the complexity of the class, and the second says what that class can do:

![[A group-norm bound controls the Rademacher complexity of a ReLU network class]]

![[A norm-constrained network class shatters exponentially many points with unit margin]]

And the bound whose complexity term carries the margin in its denominator:

![[A spectral-norm bound controls the margin error of a network]]

Read together, the four say this. The complexity of a class of networks at a bound on a group norm of its weights is at most that bound times a factor that depends on the width and the depth; the same class of ReLU networks shatters $2^d$ points of the hypercube (inputs of norm $\sqrt d$, not of the unit ball) with unit margin; and the classification error of a network is bounded by its empirical margin risk plus a term that scales with the product of the spectral norms of its weight matrices over the margin.

## Evidence and limits

No interactive figure of this wiki plots a margin bound, so the page shows none.

The evidence for margin bounds is a set of theorems and, for the network case, one empirical study. The theorems are exact in what they bound: [[A margin bound controls the error of a linear predictor by the fraction of the training examples it gets wrong with a small margin]] holds for every predictor of norm at most one and every threshold, and [[A spectral-norm bound controls the margin error of a network]] holds for every network with the given weight matrices, whatever algorithm produced them. The empirical study is [[bartlett2017spectrally]]'s: on an AlexNet trained with SGD on MNIST and CIFAR-10, with the original labels and with random ones, the bound, the Lipschitz constants (the product of the spectral norms of the weight matrices) and the excess risks are all in direct correlation, and normalizing the Lipschitz constants by the margin neutralizes their growth across epochs, where the raw constants grow (Section 1 and Section 2 of the source); a separate comparison of margin distributions reports that on the margin bounds cifar100 is as hard as cifar10 with random labels. The same source reports that $\ell_2$ regularization, weight decay, does not visibly shift the margin distributions (Figure 4(b) of the source), and asks as an open question whether a regularization can be designed that improves margins.

The limits are the ones the sources state. The bound of [[A spectral-norm bound controls the margin error of a network]] is stated for feedforward networks with fixed nonlinearities, its correction factor beyond the product of spectral norms is specific to the proof, and it says nothing about the algorithm that finds the weights: [[bartlett2017spectrally]] write that what is missing is an analysis showing that SGD returns large-margin predictors. The norm-based bounds of [[A group-norm bound controls the Rademacher complexity of a ReLU network class]] and [[A norm-constrained network class shatters exponentially many points with unit margin]] are for the hypothesis classes that a norm defines and are about ReLU networks; they bound the complexity of the class and not the solution an algorithm returns, and [[neyshabur2015norm]] report no experiments. [[zhang2017understanding]] expect that the Rademacher complexity of a class that fits random labels perfectly is near its trivial upper bound, so the bounds built on it are vacuous for such a class, and [[dziugaite2017computing]] compute path-norm Rademacher bounds on SGD solutions of ReLU networks and find them vacuous; [[Uniform convergence]] records both.

## Relation to other ideas

- [[Uniform convergence]] is the property a margin bound refines: the margin bound replaces the training error of the class by its margin risk, which is the training error of a coarser loss.
- [[Rademacher complexity]] is the measure that the second term of every bound on this page is: the network bounds differ in how they bound the Rademacher complexity of the margin-loss class, by a group norm of the weights in one case and by the product of the spectral norms in the other.
- [[Maximum-margin classifier]] is the solution that the margin of the definition picks out, and [[Max-margin bias on separable data]] is the page on what an algorithm converges to: the theorem there says that gradient descent reaches the maximum-margin direction, and the bound here says that a large margin is a small bound. The two meet at the quantity and not at the conclusion.
- [[Implicit bias of homogeneous networks]] is the network case of that bias: the limit of the normalized parameters is a Karush–Kuhn–Tucker point of a margin-maximization problem in parameter space, which is a margin of the network's output and not of a linear predictor.
- [[Perceptron convergence theorem]] is the oldest statement on this page's quantity: on separable data the number of mistakes is at most the squared radius of the data over the squared margin, which is the same trade-off as the bound above, in the online setting and without a distribution.
- [[Norm-based generalization bounds]] is the page that collects the norm-based bounds this page states for networks; it is planned and not written.