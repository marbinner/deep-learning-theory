---
type: result
summary: "In online permuted MNIST the fall in accuracy comes with more constant units, a larger average weight magnitude and a lower effective rank of the representation."
rigor: empirical
provenance: published
source: "[[dohare2023maintaining]]"
locator: "Section 4, Figure 3"
assumes: ["[[Permuted MNIST]]", "[[Rectified linear activation]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
unreported: ["initialization"]
shows: ["[[Loss of plasticity]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

In [[Permuted MNIST|online permuted MNIST]], with a network of three hidden layers of 2000 [[Rectified linear activation|rectified]] units trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] on the [[cross-entropy loss]], the fall of accuracy across 800 tasks comes with three changes in the network: the fraction of dead units — those whose output is zero on a sample of two thousand images drawn at the start of each task — rises, to 25% after 800 tasks at a step size of 0.01; the average absolute value of the weights rises; and the effective rank of the representation of the network falls, where the effective rank of a matrix is the exponential of the entropy of its normalized singular values.

```quote
For the step size of 0.01, up to 25% of units die after 800 tasks. [...] We found that loss of plasticity is correlated with an increasing weight magnitude, a decrease in the effective rank of the representation, and an increase in the fraction of dead units. Each of these correlates partially explains the loss of plasticity faced by backpropagation.
```

## Method

A unit is counted as dead when its output is zero on every one of two thousand randomly drawn images; the average weight magnitude is the sum of the absolute values of all the weights divided by their number; and the effective rank is computed on the representation of a layer on the same two thousand images. The fraction of dead units and the effective rank are measured before training on each task, and the paper does not say at what points the average weight magnitude is measured. Each curve is an average over 30 runs, with a shaded band of one standard error. The runs are those of the online permuted MNIST experiment, at several step sizes, with the weights drawn from a Kaiming distribution, which the source names and does not specify further.

## Remarks

- The paper states these as correlations and says that each of them "partially explains" the loss; it does not show that any of them causes it (Section 4).
- [[lyle2023understanding]] measure the same kinds of quantity across a family of reinforcement learning problems and find no consistent sign of correlation between any of them and plasticity, which this note records as the separate result [[No single network statistic tracks plasticity across problems]].
- The source defines the effective rank as the exponential of the entropy of the normalized singular values, which is the quantity [[Effective rank of a matrix (definition)]] defines without the exponential; the exponential is monotone, so a fall in one is a fall in the other.
