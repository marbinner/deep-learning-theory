---
type: result
summary: Across fully connected, convolutional and LSTM networks on four classification datasets, the probability that the optimizer finds a function is strongly correlated with the Bayesian posterior probability of that function.
rigor: empirical
provenance: published
source: "[[mingard2021sgd]]"
locator: "Section 1.1 and Section 4"
assumes: ["[[MNIST]]", "[[Fashion-MNIST classification]]", "[[IMDb sentiment classification]]", "[[Ionosphere classification]]", "[[Cross-entropy loss]]", "[[Squared loss]]", "[[Training stops at zero training error]]", "[[Stochastic gradient descent (definition)]]", "[[Truncated Gaussian initialization]]", "[[Adam]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]", "[[Recurrent networks]]"]
about: ["[[SGD as a Bayesian sampler]]"]
supports: ["[[The exponential bias of the Bayesian posterior extends to the whole range of generalisation error]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

For a [[Multilayer perceptron|fully connected network]], a [[Convolutional networks|convolutional network]] and an [[Recurrent networks|LSTM]], on [[MNIST]], [[Fashion-MNIST classification|Fashion-MNIST]], [[IMDb sentiment classification|IMDb]] and [[Ionosphere classification|Ionosphere]], trained from a [[Truncated Gaussian initialization|truncated Gaussian initialization]] by [[Stochastic gradient descent (definition)|stochastic gradient descent]] or by [[Adam]], [[Training stops at zero training error|stopped at zero training error]], with the [[Cross-entropy loss|cross-entropy loss]] or the [[Squared loss|squared loss]], the [[Optimiser probability|probability that the optimiser finds a function]] is strongly correlated with the [[Bayesian posterior over functions|Bayesian posterior probability]] of that function, and the functions that the posterior favours are among those that the optimizer finds. The agreement is to first order on a log scale; the source reports measurable second-order differences that depend on the hyperparameters and on the optimizer.

```quote
$P_{\textrm{SGD}}(f|S)\approx P_{\textrm{B}}(f|S)$ for a range of architectures, including FCNs, CNNs and LSTMs, applied to datasets such as MNIST, Fashion-MNIST, an IMDb movie review database and an ionosphere dataset.
```

## Method

The optimiser probability is estimated by training the network $10^{4}$ to $10^{6}$ times from fresh draws of the initialization, stopping each run at the first epoch with 100% training accuracy, and recording the labels the network gives on a test set of 100 inputs for the image datasets and 50 for the others; the frequency of each labelling is the estimate. The Bayesian posterior is estimated with the neural network Gaussian process approximation, by sampling from the Gaussian posterior for the squared loss and by expectation propagation for the cross-entropy loss. The training sets are 10,000 examples for the fully connected and convolutional networks on MNIST and Fashion-MNIST, 45,000 for the LSTM on IMDb, and 301 for the fully connected network on Ionosphere, whose hidden layers have width 256.

## Remarks

- The functions are distinguished by their labels on a test set, so two networks that differ on inputs outside it are the same function for the measurement.
- The posterior is exact only in the infinite-width limit; the networks have wide but finite hidden layers, and the source uses that limit as an approximation (Section 3.1.3).
- The source also reports the agreement for Adagrad, Adadelta and RMSprop (Section 1.1 and Section 5.2); this note records the two optimisers that the wiki has notes for, SGD and Adam.
- The fully connected network of the Ionosphere experiment has three hidden layers of width 256 rather than the two of width 1024 of the other fully connected experiments (Section 4.5).
- The agreement is an observation on the architectures, datasets, losses and optimisers named, and the source does not prove it for SGD in general.
