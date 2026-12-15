---
type: result
summary: "On MNIST with randomly permuted training labels, more label noise slows training and clean examples are learned faster than corrupted ones."
rigor: empirical
provenance: published
source: "[[chatterjee2020coherent]]"
locator: "Section 2.1, Section 2.3 and Figure 1"
assumes: ["[[MNIST]]", "[[Randomised training labels]]", "[[Xavier initialization]]", "[[No explicit regularization]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Coherent gradients]]"]
review: draft
---

On [[MNIST]], a fully connected network with one hidden layer of 2048 ReLU units and a 10-way softmax output, initialized with [[Xavier initialization]] and trained with the [[Cross-entropy loss|cross-entropy loss]] and [[No explicit regularization|no explicit regularizers]] by vanilla [[Stochastic gradient descent (definition)|stochastic gradient descent]] with a [[Constant learning rate|constant learning rate]] of $0.1$, minibatch size $100$ and $10^{5}$ steps, is trained on variants in which a fraction of the training examples — 0%, 25%, 50%, 75% or 100% — is chosen at random and their labels are randomly permuted, while the test labels are left unchanged. As the fraction rises, the time taken to reach a given accuracy rises. The pristine examples, whose labels were kept, are learned faster than the corrupt ones and at rates closer to the 0% noise run, and their learning rate falls as the number of pristine examples falls.

```quote
The results are in agreement with the qualitative predictions made above:

- 1.

In general, as noise increases, the time taken to reach a given level
of accuracy (i.e., realized learning rate) increases.

- 2.

Pristine examples are learned faster than corrupt examples. They
are learned at a rate closer to the 0% label noise rate whereas the corrupt
examples are learned at a rate closer to the 100% label noise rate.

- 3.

With fewer pristine examples, their learning rate reduces. This is
most clearly seen in the first few steps of training by comparing say
0% noise with 25% noise.
```

## Method

The baseline is the standard MNIST dataset, 60,000 training examples and 10,000 test examples, each a 28x28 grayscale handwritten digit with one of ten labels (Section 2.1). The network is fully connected with one hidden layer of 2048 ReLU units and a 10-way softmax output, initialized with Xavier and trained by vanilla SGD without momentum on cross entropy, with a constant learning rate of $0.1$, minibatch size 100, for $10^5$ steps (about 170 epochs), and no explicit regularizers. Each noisy dataset is built by taking 25%, 50%, 75% or 100% of the training examples at random and randomly permuting their labels, leaving the other labels and the test set unchanged; with ten classes an example in the corrupted subset keeps its label with probability about $0.1$, so the proper accuracy of the dataset is $75\% + 0.1\cdot 25\% = 77.5\%$ at 25% noise. All five variants reach 100% training accuracy. Figure 1 of the source reports training and validation accuracy, training loss, and the first training step at which each example is learned; Figure 2 reports the fractions of the loss reduction attributable to pristine and corrupt examples, estimated from a sample of 400 per-example gradients over 600 weights (300 in each layer), and Figure 3 reports the mean cumulative contribution of a pristine and a corrupt example over the first 10 steps.

## Remarks

- The source describes its evidence as perturbative experiments in support of the coherent gradients hypothesis, not as a proof of it.
- The paper says that a direct verification of the hypothesis is challenging because which examples are similar changes as the parameters change; adding label noise is used as a way to reduce similarity between examples.
