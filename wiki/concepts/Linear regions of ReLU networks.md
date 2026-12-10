---
type: concept
summary: "A ReLU network is piecewise linear, and the number of pieces grows very differently in the worst case and in the typical case."
home: "[[Expressivity]]"
prerequisites: ["[[Multilayer perceptron]]", "[[Depth separation]]"]
frameworks: []
models: []
explains: []
status: established
review: draft
---

> [!claim]
> A [[Rectified linear activation|rectified linear]] network computes a piecewise linear function whose [[Linear region|linear regions]] can number exponentially many in the depth for specially chosen weights, yet at initialization, with weights drawn independently from a fixed distribution symmetric around $0$ with variance $2/\text{fan-in}$, the expected number of regions a line crosses grows at most linearly in the number of neurons; and for an input dimension at least the depth times the width, a deep network can have strictly fewer regions than a shallow one of the same total width.

A **linear region** of a rectified network is a maximal connected set of inputs on which the network is linear ([[Linear region]]). The number of these regions is a measure of how nonlinear the function the network computes is: each region is a piece of a linear map, and a function with many pieces can separate inputs that a linear map cannot. The count is a worst-case-or-typical question, and [[hanin2019complexity]] draw exactly this contrast in Section 2: the theoretical maximum is exponential in the depth, but for weights drawn at random the two answers are very different. For specially chosen weights the number grows exponentially in the depth ([[montufar2014number]], Theorem 4), which is one way depth buys expressivity; but for weights drawn independently from a fixed distribution symmetric around $0$ with variance $2/\text{fan-in}$, the expected number of regions along a line grows at most linearly in the number of neurons ([[hanin2019complexity]], Corollary 4), whatever the depth; and when the input dimension is large relative to the width, a deep network can have strictly fewer regions than a shallow one of the same total width ([[serra2018bounding]], Corollary 3). None of the three papers states what training does to the count as a theorem.

## Intuition

Every unit of a rectified network is constant on one side of a hyperplane and linear on the other. The hyperplanes of one layer cut the input space into cells; the cells of the first layer are the regions of a single hidden layer, and their number is the Zaslavsky count $\sum_{j=0}^{d}\binom{m_1}{j}$ for $m_1$ units in dimension $d$ ([[montufar2014number]], Section 2.2). A deeper layer's hyperplanes are pulled back through the earlier layers, so they bend where they cross an earlier boundary, and each layer can cut every region of the layer below into several pieces. The question is how many pieces a layer can make of each region, and whether the cuts compound.

They compound in the worst case. [[montufar2014number]] build a network whose first hidden layer folds the $d$ inputs into $\lfloor m/d \rfloor$ disjoint blocks of $d$ coordinates, each a copy of the input; a deeper layer then replicates the computation of the layer below on each of the $\lfloor m/d \rfloor^{d}$ blocks. The number of regions is multiplied by a factor that depends on the width at every layer, so it grows like $\lfloor m/d \rfloor^{d(L-1)}$ times the count of the last layer: exponential in the depth $L$ ([[montufar2014number]], Theorem 4). The construction is explicit, and the weights that realize it are special.

They do not compound at random. [[hanin2019complexity]] argue that a neuron with pre-activation $z(x)$ whose gradient is of order one cannot oscillate much over a compact set, so the equation $z(x) = \beta$ for its bias has about a constant number of solutions on average; each neuron therefore adds a constant number of regions on average, and the total grows linearly in the number of neurons, not exponentially in the depth (Section 2.1). The exponential configurations are numerically unstable: the source illustrates this on Telgarsky's sawtooth network, where adding Gaussian noise to the weights and biases drastically reduces the number of linear regions ([[hanin2019complexity]], Section 2.1, Figure 3).

> [!notation]
> - $z(x)$ — the pre-activation of one neuron on the input $x$, a scalar that the neuron's activation is applied to.
> - $\beta$ — the bias of that neuron.

The dimension cuts the other way when it is large. [[serra2018bounding]] show that the upper bound on the number of regions is sensitive to narrow layers, the bottleneck effect: an index $j_l$ that counts the active units of layer $l$ is limited by the widths of the layers before it, so a deep network whose width is small relative to the input dimension cannot reach the count of a shallow network of the same total width, and the ratio of the two counts goes to zero as the depth grows (Corollary 3).

## The smallest model that shows it

The one-dimensional input is the smallest setting in which the maximum is known exactly. For input dimension $1$ and every hidden width $m_l \ge 3$, the maximal number of linear regions of a rectified network with $L$ hidden layers is exactly $\prod_{l=1}^{L}(m_l + 1)$ ([[serra2018bounding]], Theorem 7): the upper bound of the general theorem reduces to this product, and a construction attains it by replicating $n+1$ regions at each layer instead of the $n$ of [[montufar2014number]], by keeping the image of every region of dimension one (Section 3.2). The count is exponential in the depth for a fixed width.

The same network at random is the counterpoint. A one-dimensional rectified network with input and output dimension $1$, whose weights are drawn independently from a symmetric distribution with variance $2/\text{fan-in}$, has, at initialization, an expected number of regions along any interval approximately equal to the length of the interval times the number of neurons ([[hanin2019complexity]], informal Theorem 1): a shallow and a deep network with the same number of neurons have the same expected count by this measure.

## Formal statement

The setting is a [[Multilayer perceptron|multilayer perceptron]] with [[Rectified linear activation|rectified linear]] activation, input dimension $d$, $L$ hidden layers of widths $m_1, \ldots, m_L$, and the [[Linear region]] of the function it computes. The first result is the worst-case lower bound: for every hidden width at least $d$, some choice of weights gives exponentially many regions in the depth.

![[Linear regions of a folded rectifier network grow exponentially in depth]]

The second result is the upper bound that the worst case cannot exceed: the maximal count is at most a sum of products of binomial coefficients over the layer widths, tight for one hidden layer.

![[The number of linear regions of a rectified network is at most a product of binomials]]

The third result pins the maximum exactly in one input dimension: it is the general upper bound of Theorem 1 simplified to $d = 1$, where it is exact.

![[In one input dimension the maximal number of linear regions is the product of one plus each width]]

The fourth result is the failure of the depth advantage when the input dimension is large: a deep network can have strictly fewer regions than a shallow one of the same total width.

![[With a wide input a shallow network has more linear regions than a deep one of the same total width]]

The fifth result is the typical case: at initialization with independent non-degenerate weights, the expected number of regions along a line grows at most linearly in the number of neurons.

![[At initialization the expected number of linear regions along a line grows linearly in the neurons]]

## Evidence and limits

The three sources measure the count in three settings — the maximum over the parameters of a rectifier network ([[montufar2014number]], [[serra2018bounding]]) and the expectation at initialization ([[hanin2019complexity]]) — and together show that the count depends on the weights and on the dimension in ways the architecture alone does not fix. [[montufar2014number]] prove a lower bound by an explicit construction, and the bound is attained by those weights; it is not a bound on every network, and the source does not claim the maximum is exponential for every choice of weights. [[serra2018bounding]] prove an upper bound that is tight for one hidden layer and exact in one input dimension, and they show by example that the deep-versus-shallow comparison reverses when the input dimension is large; their upper bound is not known to be tight for more than one hidden layer, and their exact counts come from a mixed-integer program that, to count only the non-degenerate cases, maximizes the minimum output of an active neuron (Section 5). [[hanin2019complexity]] prove an upper bound on the expected boundary volume at initialization under density assumptions on the weights, and their experiments on trained MNIST networks report the number of regions along a line staying within a small constant of its value at initialization during training (Section 3.1); the experiments are on one dataset and on trained networks, while the theorem is about the initialization.

None of the three papers states what training does to the count as a theorem: [[montufar2014number]] discusses stability under perturbation but not gradient descent, [[hanin2019complexity]] reports the count during training empirically, and [[serra2018bounding]] conjectures that configurations with very many regions may not generalize well. The count is a property of the function the network computes, and the exponential construction realizes a function that no training procedure is claimed to find; the linear typical count is a statement about the initialization, and the source's experiments during training are empirical, not a theorem about trained networks. The region count also depends on the definition: [[serra2018bounding]] note that counting activation patterns and counting maximal connected sets differ in degenerate cases, and that their bounds hold for both definitions.

No figure in this wiki plots the number of linear regions of a network: the figures that exist are about supervised learning, kernels and training dynamics, and none of them counts the pieces of a rectified network. The page therefore shows no figure, and this is the one warning that remains.

## Relation to other ideas

- [[Depth separation]] is the approximation-theoretic counterpart: there a deep network represents a target with a constant number of units per layer that a shallower one needs exponentially many units to approximate. The region count is a different measure of the same depth advantage, and the sawtooth of [[telgarsky2016benefits]] is the other exponential construction: its Lemma 8 bounds the crossing number of the composed function — its number of oscillations — by a quantity with the number of layers in the exponent, not the number of linear regions.
- [[Approximation rates]] measures the cost of accuracy for a whole class of targets; the region count measures the complexity of the function a network computes, with no target in sight. A network with many regions can represent a complicated function, but the count says nothing about which function, or about the error of approximating a given one.
- [[Curse of dimensionality]] enters through the input dimension in [[serra2018bounding]]: for a large input dimension relative to the width, the deep network's bound plateaus below the shallow network's count, so the depth advantage reverses.
- [[Universal approximation theorem]] is the qualitative statement that one hidden layer suffices; the region count quantifies how much more a deep network can piece together than a shallow one, and [[hanin2019complexity]] show that at initialization the two are equal by the measure of regions along a line.
- [[Multilayer perceptron]] is the architecture of every statement on this page; none concerns a convolutional, recurrent or attention network as such, though the bounds of [[serra2018bounding]] and [[hanin2019complexity]] extend to feed-forward networks with arbitrary connectivity.