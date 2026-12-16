---
type: result
summary: The per-example forgetting counts on CIFAR-10 correlate at 89.2% on average between random seed pairs, at 97.6% between two sets of five seeds, and a control that shuffles the gradient updates produces at most two events per example.
rigor: empirical
provenance: published
source: "[[toneva2019empirical]]"
locator: "Section 4, Appendix 12"
about: ["[[Example difficulty]]"]
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[A ResNet18 with cutout on CIFAR-10 or CIFAR-100]]", "[[A ResNet18 classifier trained by stochastic gradient descent with Nesterov momentum and a divided learning rate]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, regime]
review: draft
---

On [[CIFAR-10]] with a ResNet18 trained by stochastic gradient descent, the [[Forgetting count|forgetting counts]] of the training examples are much the same from one run to another. The average Pearson correlation of the counts between two of ten random seeds is 89.2%; splitting the ten seeds into two sets of five, the cumulated counts of the two sets correlate at 97.6%; and over 100 seeds the confidence interval of the average of five seeds is tight for the least forgotten examples, so they can be ranked confidently. A control that applies the same gradients in shuffled order instead of in SGD order — random updates whose statistics match the true ones — produces forgetting events at most twice per example, mostly fewer than once, so the counts are not a by-product of random flips.

```quote
From one seed to another, the average Pearson correlation is $89.2\%$. When randomly splitting the $10$ different seeds into two sets of $5$, the cumulated number of forgetting events within those two sets shows a high correlation of $97.6\%$. [...] examples are being forgotten “by chance” a small number of time, at most twice and most of the time less than once.
```

## Method

The ResNet18 with cutout of the source's CIFAR-10 setup, cross-entropy loss, stochastic gradient descent with Nesterov momentum $0.9$ and a divided learning rate; the source states no epoch count for this experiment. Ten seeds give the pairwise correlations; the counts are computed at every presentation of an example in a minibatch. For the chance control, a clone of the base classifier, initialized with the same random weights, receives at each step the gradients of the base classifier with their order shuffled, which keeps their statistics matched to the SGD run, and its forgetting events are counted the same way, averaged over five seeds.

## Remarks

- The chance control measures forgetting under updates whose gradient statistics match the SGD ones but whose order is random; it bounds what the metric can produce with no learning signal, and the source reads the small counts under it as evidence against the ordering being an artifact.
- The correlations are between counts of the same runs' architecture and hyperparameters; the source does not report seed stability for the MNIST datasets.
