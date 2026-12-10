---
type: result
summary: For fully connected networks on MNIST and CIFAR-10, the estimated tail index of the gradient noise does not rise as the minibatch grows, so a larger batch does not make the noise Gaussian.
rigor: empirical
provenance: published
source: "[[simsekli2019tail]]"
locator: "Section 4, Effect of the minibatch size"
assumes: ["[[CIFAR-10]]", "[[MNIST]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
unreported: ["initialization"]
shows: ["[[Heavy-tailed distribution]]"]
quantity: ["[[Tail index]]"]
contradicts: ["[[Gradient noise is Gaussian for large minibatches early in training]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Heavy-tailed gradient noise]]"]
review: draft
---

For [[Multilayer perceptron|fully connected networks]] on MNIST and [[CIFAR-10]] trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[cross-entropy loss]], with the minibatch size varied from one to the whole training set, the estimated tail index of the stochastic gradient noise does not increase: it stays almost the same at depth two and moves only within a small interval at depth four, and it remains far below two. The authors state this as the opposite of the belief that a large minibatch makes the gradient noise Gaussian.

```quote
These rather remarkable results show that, as opposed to the common belief that the gradient noise behaves similar to a Gaussian for large $b$, the tail-index does not increase at all with the increasing $b$. We observe that $\alpha$ stays almost the same when the depth is $2$ and it moves in a small interval when the depth is set to $4$.
```

## Method

The noise is measured as in [[Gradient noise in deep networks is heavy-tailed]]: the full gradient is compared with the gradients of disjoint minibatches of the chosen size, and the concatenated differences are given to the estimator of Mohammadi et al. (2015). The depth is fixed at two and at four, the minibatch size ranges over the values plotted in the paper, and the remaining settings are those of the rest of the paper: the cross-entropy loss, SGD without momentum or weight decay, a learning rate of 0.1 unless varied, and three seeds. The paper reports the train and test accuracies as the same for the different minibatch sizes.

## Remarks

- The statement is about the gradient noise at the parameters of the runs, not about the stationary distribution of the iterates.
- [[panigrahi2019non]] reaches the opposite conclusion for large batches with Gaussianity tests rather than a tail-index estimate, and argues that the estimator used here assumes the very stability that its measurements are meant to support.
