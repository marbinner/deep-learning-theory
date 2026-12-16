---
type: result
summary: On MNIST a 784-1000-10 logistic network trained by feedback alignment reaches a mean test error of 2.1 percent over 20 runs, against 2.4 percent for backpropagation.
rigor: empirical
provenance: published
source: "[[lillicrap2014random]]"
locator: "Main text, Figure 2a and Methods Summary"
assumes: ["[[MNIST]]", "[[Three-layer logistic network for feedback alignment on MNIST]]", "[[Uniform random initialization of the forward weights in feedback alignment]]", "[[Squared loss]]", "[[Feedback alignment]]", "[[Feedback alignment on MNIST with weight decay and fixed learning rate]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [regime]
review: draft
---

Train a $784$-$1000$-$10$ fully connected network of logistic sigmoid units on MNIST with [[Feedback alignment]], from uniform random forward weights, under squared error with weight decay $10^{-6}$, learning rate $10^{-3}$, and weight updates as in the source's Methods Summary. Over twenty runs, feedback alignment reaches a mean test error of $2.1\%$, while backpropagation reaches $2.4\%$, and the source reports that feedback alignment learns as quickly as backpropagation and develops similar feature detectors.

```quote
Feedback alignment learning also solves nonlinear, real-world problems.
We ran it on a benchmark classification problem (Fig. 2a), learning to recognize handwritten digits17 (see Methods).
On this task, backprop brings the mean error on the test set to 2.4% (average of n=20 runs).
Feedback alignment learns as quickly as backprop, reaches 2.1% mean error (n=20), and develops similar feature detectors (Supplementary Fig. S1).
As measured by the angle, $\Delta\mathbf{h}_{\mathrm{FA}}\measuredangle\Delta\mathbf{h}_{\mathrm{BP}}$, feedback alignment quickly learns to use the random weights to transmit useful error information to the hidden units (Fig. 2b).
Even when we randomly remove 50% of the elements of the $W$ and $B$ matrices, so that neurons in $\mathbf{h}$ and $\mathbf{y}$ have a 25% chance of reciprocal connection, feedback alignment still matches backprop (2.4% mean error; n=20).
```

## Method

The network has $784$ inputs and $1000$ hidden and $10$ output logistic sigmoid units with adjustable input biases. The training set has 60,000 MNIST images and performance is measured on the 10,000-image test set as the percentage of classification errors. Both algorithms use squared error, weight decay $10^{-6}$, learning rate $\eta = 10^{-3}$, and 20 runs; the results are the means over those runs. The feedback matrix $F$ is drawn uniformly with scale selected by manual search, and the experiment compares mean test error and learning speed.

## Remarks

- The source reports $2.1\%$ for feedback alignment and $2.4\%$ for backpropagation as means over $n=20$ runs, and says the two learn at similar speed.
- The source also reports that removing half of the entries of both the forward weights and the feedback matrix leaves feedback alignment still matching backpropagation at $2.4\%$ mean error over 20 runs.
- This is a small fully connected benchmark with one hidden layer; it is not evidence that feedback alignment scales to larger networks or deeper architectures. [[Feedback alignment and direct feedback alignment do not scale to ImageNet]] reports the larger-scale comparison.
