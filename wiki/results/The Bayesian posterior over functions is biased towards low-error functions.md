---
type: result
summary: On MNIST with a fully connected network, the Bayesian posterior over functions is exponentially biased towards functions of low generalisation error, spanning many orders of magnitude.
rigor: empirical
provenance: published
source: "[[mingard2021sgd]]"
locator: "Section 4.1, Figure 1(b)"
assumes: ["[[MNIST]]", "[[Cross-entropy loss]]", "[[Gaussian initialization of a fully connected network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[SGD as a Bayesian sampler]]"]
supports: ["[[The exponential bias of the Bayesian posterior extends to the whole range of generalisation error]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

For a fully connected network with two hidden layers of 1024 ReLU units on [[MNIST]], with the [[Cross-entropy loss|cross-entropy loss]] and the 0-1 likelihood that the function fits the training sample, the [[Bayesian posterior over functions]] is exponentially biased towards functions of low generalisation error: the mean log posterior probability falls nearly linearly with the number of misclassified test inputs, so that a function with a few errors carries many orders of magnitude more posterior probability than a function with many errors. Over half of the functions misclassify about half of a test set of 100 inputs, while only a percentage of order $10^{-23}$ misclassifies at most 3; the posterior must on average give a probability many orders of magnitude higher to low-error functions than to high-error ones to show the behaviour that is measured, and Figure 1(b) shows it.

```quote
Figure 1(b) can be interpreted as showing that the inductive bias encoded in $P_{\textrm{B}}(f|S)$ gives good generalisation. More precisely, we find that $P_{\textrm{B}}(f|S)$ is exponentially biased towards functions with low generalisation error.
```

## Method

The posterior probability is computed for functions sampled at each generalisation error on a test set of 100 inputs, 20 random functions per error value, with the expectation propagation approximation to the neural network Gaussian process posterior. The mean of the log posterior probability at each error is compared with the number of functions that have that error, and the product of the two is the probability mass at that error.

## Remarks

- The statement is about the posterior over functions that fit the training set, and not about the posterior of a network trained by SGD; the source compares the two in [[SGD finds functions in proportion to their Bayesian posterior]].
- The source cannot measure the optimiser probability for functions of high error, and it says that it can only conjecture the same exponential behaviour for SGD over the whole range (Section 4.1).
- The measurement is on one architecture, one dataset and one loss; the source reports the same qualitative bias for the other architectures and datasets of its experiments.
