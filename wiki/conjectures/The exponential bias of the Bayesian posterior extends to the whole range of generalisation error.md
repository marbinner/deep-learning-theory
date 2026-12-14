---
type: conjecture
summary: The probability that SGD finds a function follows the same exponential decrease with generalisation error as the Bayesian posterior, over the whole range of error and not only over the low-error functions the experiments sample.
status: open
provenance: published
source: "[[mingard2021sgd]]"
locator: "Section 4.1"
assumes: ["[[MNIST]]", "[[Cross-entropy loss]]", "[[SGD stopped at zero training error]]", "[[Truncated Gaussian initialization]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[SGD as a Bayesian sampler]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The probability that [[Stochastic gradient descent (definition)|SGD]] finds a function follows the same exponential decrease with generalisation error as the [[Bayesian posterior over functions]], over the whole range of error and not only over the functions of low error that the experiments can sample: the mean log probability that the optimiser finds a function of a given error falls nearly linearly with the error, as the mean log posterior probability does.

```quote
However, at the moment we can only conjecture that $P_{\textrm{SGD}}(f|S)$ follows the same exponential behaviour as $P_{\textrm{B}}(f|S)$ over the whole range of $\epsilon_{G}$.
```

## Evidence

The source measures the optimiser probability only for functions of low generalisation error, because functions with many errors are too improbable to be found by sampling. Over the range it can measure, it reports the agreement of [[SGD finds functions in proportion to their Bayesian posterior]], and the posterior's own exponential bias in [[The Bayesian posterior over functions is biased towards low-error functions]]. The conjecture extends both to the whole range.

## Remarks

- The conjecture is the source's own, stated in Section 4.1; it is not proved there.
- It is a conjecture about the functions found by training to zero training error on the settings of the source's experiments, and not about every model or dataset.
