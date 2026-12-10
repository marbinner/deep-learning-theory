---
type: concept
summary: Bounds on the generalization error of a network that scale with norms of its weights and its margin rather than with the number of its parameters.
home: "[[Generalization]]"
prerequisites: ["[[Rademacher complexity]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A network's capacity can be bounded by norms of its weights and the size of its margin rather than by its parameter count, and for some network classes the dependence on the norm is tight, but on trained networks the spectral bound has correlated negatively with the generalization gap.

A **norm-based generalization bound** controls the difference between the test and training error of a network by the size of its weights and the confidence of its predictions, and not by the number of its parameters. The idea comes from linear classifiers, whose capacity [[neyshabur2015norm]] describes as bounded in terms of the norm alone, when the norm of the data is also bounded, even in infinite dimension. For a network the norm of the whole weight vector is replaced by a product of the norms of the layers, as [[neyshabur2018pacbayes]] states, and the margin enters as the gap between the score of the correct class and the largest other score. Such bounds matter because a network that fits its training set can have more parameters than training examples: as [[bartlett2017spectrally]] put it, an analysis based only on the number of labellings is doomed when the function class can fit all of them, so it cannot distinguish the class from the collection of all functions.

## Intuition

A hypothesis class that can fit every labelling of a sample has no capacity control at all: the classical VC dimension of a network grows with the number of its edges, and [[bartlett2017spectrally]] observe that a bound based on it cannot distinguish a network that fits all labels from the collection of all functions. Norm-based bounds take a different route. They restrict the class to the functions that some weight setting of bounded norm can compute, and they measure the capacity of that class on the sample through its [[Rademacher complexity]]. The group-norm bound below has no dependence on the width when $q \le p^\star$, as [[neyshabur2015norm]] shows, so a class of very wide networks can have a bounded Rademacher complexity.

Three norms recur. The **group norm** takes an $\ell_p$ norm over the incoming weights of each unit and then an $\ell_q$ norm over the units, or aggregates the layers by multiplication; the **path norm** sums over the paths from the inputs to the output the product of the absolute values of the weights along the path; the **spectral norm** of a layer is its largest singular value, and the product of the spectral norms bounds how much the network can stretch an input. A ReLU network is homogeneous: scaling the incoming weights of a unit by a constant and the outgoing weights by its inverse leaves the computed function unchanged, as [[neyshabur2015norm]] uses. The norms therefore measure a representation of the function and not the function alone, and the bounds are stated for the smallest norm over the representations.

## The smallest model that shows it

Take a linear predictor, which is the base case of the group-norm bound below: a network of depth $L = 1$. Take $p = 2$ and $q = 2$. The layer-wise group norm is then the Euclidean norm $\Gamma$ of the weight vector, and the bound reads

$$\operatorname{Rad}_n \le \Gamma\,\mathcal{R}^{\mathrm{linear}},$$

where $\mathcal{R}^{\mathrm{linear}}$ is the Rademacher complexity of the linear predictors of unit Euclidean norm on the same sample. The explicit form of the bound for $1 \le p \le 2$ gives

$$\mathcal{R}^{\mathrm{linear}} \le \sqrt{\frac{2\max_i \lVert x_i \rVert^2}{n}},$$

so the class of linear predictors whose weight vector has norm at most $\Gamma$ has Rademacher complexity at most $\Gamma\sqrt{2\max_i \lVert x_i \rVert^2/n}$. The input dimension $d$ does not appear: only the norm of the weight vector and the scale of the inputs enter. The network bounds below replace the norm of the weight vector by a product of the norms of the layers.

## Formal statement

The first bound is for the class of ReLU networks on a layered graph whose layer-wise group norm is bounded. It controls the [[Rademacher complexity (definition)]] of the class and makes the dependence on the width and the depth explicit.

![[A group-norm bound controls the Rademacher complexity of a ReLU network class]]

The group norm aggregates the layers by multiplication. A second norm, the path norm, sums over the paths through the network, and its bound does not depend on the width at all, which lets it hold on any directed acyclic graph and not only on a layered one.

![[A path-norm bound controls the Rademacher complexity of a network on any graph]]

The third bound is for the classification error itself rather than for the Rademacher complexity of a class. It is stated through the margin, and its leading term is the product of the spectral norms of the layers divided by the margin.

![[A spectral-norm bound controls the margin error of a network]]

The same product of spectral norms can be reached by a PAC-Bayes argument, with the Frobenius norms of the layers in place of the $(2,1)$ norms of the covering-number proof.

![[A PAC-Bayes bound scales with the product of spectral norms over the margin]]

## Evidence and limits

The product of the spectral norms cannot be replaced by a smaller function of the weights in general: for ReLU networks whose non-output dimensions are at least two, the Rademacher complexity of the class with spectral norms bounded by a radius is at least a constant times the norm of the data matrix times that radius.

![[A Rademacher lower bound for ReLU networks scales with the product of spectral norms]]

The group-norm bound carries a factor that grows with the width unless $1/p + 1/q \ge 1$, and the same paper shows that this width dependence is unavoidable when $1/p + 1/q < 1$ by shattering $2^d$ points with a network whose group norm shrinks as the width grows (Theorem 3 of [[neyshabur2015norm]]). The same paper shows that controlling the overall group norm rather than the layer-wise one forces a sample complexity that grows exponentially with the depth, and that the depth enters the bounds exponentially even when the layer-wise norm is bounded (Section 6 of [[neyshabur2015norm]]). The bounds are statements about classes of bounded norm, and their constants grow quickly with the depth.

What the bounds say about networks that training actually returns is a separate question. The next finding measures the spectral bound on trained convolutional networks and compares it with their generalization gap over a grid of hyperparameters.

![[The spectral bound is negatively correlated with the generalization gap across hyperparameters]]

The measurement is over one family of convolutional networks on two image datasets, and the paper says that a correlation does not establish that the measure causes the gap. It is evidence about those networks, not a theorem that the spectral bound is loose in general.

## Relation to other ideas

Norm-based bounds are one branch of [[Uniform convergence]]: they bound the capacity of a function class and then apply a [[Rademacher complexity]] argument. [[Margin theory]] supplies the other ingredient of the spectral bounds, which are stated at a margin, and [[bartlett2017spectrally]] observe that the weight matrices continue to grow during training while the margin distributions converge. The [[Generalization puzzle]] is the question that motivates them: a network can fit random labels, so its parameter count cannot explain why it generalizes on real labels, and a norm-based bound is an attempt to find a quantity that does.

The bounds are related to [[Compression bounds]]: the compression framework of [[arora2018stronger]] recovers a norm-based bound as a special case, by compressing each layer to a matrix of low stable rank. PAC-Bayes bounds are a parallel route to the same spectral quantity, and the bound of this page is one of them. The bounds are about classes of networks, not about the output of a training algorithm; the empirical study above finds that the spectral bound moves in the opposite direction to the generalization gap across the hyperparameters it varies. [[bartlett2017spectrally]] say that what is missing is an analysis showing that stochastic gradient descent returns large-margin predictors. The studies on this page measure one family of convolutional networks on two image datasets, and they do not settle which norm, if any, tracks the gap across architectures and datasets.
