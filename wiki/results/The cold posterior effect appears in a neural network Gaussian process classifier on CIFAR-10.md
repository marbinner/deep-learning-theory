---
type: result
summary: A critically initialized neural network Gaussian process classifier on CIFAR-10 has better test log-likelihood and accuracy at temperatures below one.
rigor: empirical
provenance: published
source: "[[adlam2020cold]]"
locator: "Section 2, Figure 1"
assumes: ["[[CIFAR-10]]", "[[Critically initialized neural network Gaussian process]]", "[[Inference by elliptical slice sampling]]", "[[Cross-entropy loss]]"]
shows: ["[[Cold posterior effect]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A neural network Gaussian process classifier with a critically initialized two-hidden-layer kernel on CIFAR-10 shows a cold posterior effect: temperatures below one improve both test log-likelihood and top-1 accuracy over the Bayesian posterior.

```quote
Figure 1: The cold posterior effect arises in classification problems for Gaussian processes (GPs). We use the model (1) for different temperatures $T$, training on 45K points from CIFAR10. We calculate the log-likelihood and top-1 accuracy on a test set of 10K points. As previously observed for BNNs, we find that temperatures below 1 improve both log-likelihood and accuracy.
```

## Method

The source uses the categorical Gaussian process classifier of its Equation (1), with a critically initialized neural network Gaussian process kernel with two hidden layers computed with the Neural Tangents library (Section 2). It trains on 45,000 CIFAR-10 points and evaluates test log-likelihood and top-1 accuracy on 10,000 points for different temperatures, using elliptical slice sampling to approximate the intractable Gaussian process posterior (Section 2, Figure 1).

## Remarks

- The same paper derives for Gaussian process regression that tempering scales the predictive variance by the temperature and can correct an overestimated observation noise variance.
