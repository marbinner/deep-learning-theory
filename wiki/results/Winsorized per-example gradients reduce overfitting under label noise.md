---
type: result
summary: "On MNIST with permuted labels, clipping the most extreme per-example gradients for each parameter reduces overfitting as the clipping percentage grows."
rigor: empirical
provenance: published
source: "[[chatterjee2020coherent]]"
locator: "Sections 3.1 and 3.3, Figure 4"
assumes: ["[[MNIST]]", "[[Randomised training labels]]", "[[Xavier initialization]]", "[[No explicit regularization]]", "[[Cross-entropy loss]]", "[[Winsorized stochastic gradient descent]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Coherent gradients]]"]
review: draft
---

On [[MNIST]] with the same label-noise variants and baseline training setup, replacing ordinary gradients by [[Winsorized stochastic gradient descent|winsorized gradients]] with clipping percentage $c \in \{0,1,2,4,8\}$ reduces overfitting as $c$ grows: for $c > 1$ training accuracy does not exceed the proper accuracy of the dataset, though it may fall short, and the rate at which the overfit measure grows falls with $c$. With large winsorization the training and test accuracies reach a maximum and then decline, which the source says is partly because a winsorized step is no longer necessarily a descent direction.

```quote
We see that the experimental results are in agreement with the predictions above. In particular,

- •

For $c>1$, training accuracies do not exceed the proper accuracy of the dataset, though they may fall short, specially for large values of $c$.

- •

The rate at which the overfit curve grows goes down with increasing $c$.

Additionally, we notice that with a large amount of winsorization, the training and
test accuracies reach a maximum and then go down. Part of the reason is that as
a result of winsorization, each step is no longer in a descent direction, i.e.,
this is no longer gradient descent.
```

## Method

The baseline is the MNIST setup of Section 2.1 of the source, except that the network has three hidden layers of 256 ReLU units each and is trained for 60,000 steps (100 epochs) with a fixed learning rate of $0.1$ and minibatch size 100. The datasets are the clean training set and the four noisy variants with 25%, 50%, 75% and 100% of the training labels randomly permuted as in Section 2.1. For each trainable parameter and each minibatch, the per-example gradients are computed for the 100 examples, the $c$ largest values are clipped to the $(100-c)$-th percentile and the $c$ smallest to the $c$-th percentile, and the clipped values are summed to replace the gradient coordinate, independently for every parameter (Section 3.1). The values tried are $c \in \{0,1,2,4,8\}$; $c=0$ is unmodified SGD. Figure 4 reports training accuracy, validation accuracy and a measure of overfit that corrects for the test labels not being randomized.

## Remarks

- The source reads the result as a test of the hypothesis: the strong gradient directions are those that benefit many examples, and suppressing the weak directions should limit overfitting.
- The method is expensive because it needs per-example gradients; the source computes the percentiles over the minibatch to reduce the cost.
