---
type: result
summary: The tail index of the stochastic gradient noise is estimated far below two in every configuration, and increasing the batch size towards full batch on fully connected networks leaves it almost unchanged rather than Gaussian.
rigor: empirical
provenance: published
source: "[[simsekli2019tail]]"
locator: "Section 4, Figures 4, 5 and 6"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[Gradient noise is a symmetric stable vector]]", "[[Stochastic gradient descent (definition)]]"]
unreported: [initialization, objective, regime]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[SGD noise]]"]
review: draft
---

Train a network with [[Stochastic gradient descent (definition)|stochastic gradient descent]] without momentum or weight decay, and at each logged step estimate the tail index $\alpha$ of the stochastic gradient noise — the difference between the batch gradient and the gradient on the whole training sample — from the noises of the minibatches at the current parameters. On fully connected networks on MNIST and CIFAR-10 and on AlexNets on CIFAR-10 and CIFAR-100, with cross-entropy and hinge losses and three seeds, the estimated tail index is far from two in every configuration — the variance of the estimates is around $0.001$ in the fully connected network-size experiments — and increasing the batch size from one example to the full batch has very little impact on it on the fully connected networks, against the expectation that a large batch makes the noise Gaussian.

```quote
These rather remarkable results show that, as opposed to the common belief that the gradient noise behaves similar to a Gaussian for large $b$, the tail-index does not increase at all with the increasing $b$. [...] Increasing the size of the minibatch has a very little impact on the tail-index, and as opposed to the common belief that larger minibatches result in Gaussian gradient noise, the noise is still far from being Gaussian.
```

## Method

The source partitions the training set at every logged iteration into disjoint batches of size $b$, computes the full gradient and the batch gradients at the current parameters, and concatenates the resulting gradient noises into one vector whose entries the source feeds to a consistent estimator of the stability index of a stable law (Theorem 3 of the source, a ratio of log-moments of sums and of the entries themselves). The estimator is verified on synthetic samples from a stable law before it is used. The configurations are fully connected networks of two to ten layers and two to one thousand neurons per layer on MNIST and CIFAR-10, and AlexNets with two to five hundred filters per layer on CIFAR-10 and CIFAR-100, each with cross-entropy and linear hinge losses and three random seeds, trained with plain SGD at step size $0.1$ and batch size $500$ unless the experiment varies one of them; the source reports the average of the tail-index estimates over the last ten thousand iterations, when the estimate has become stationary. The network-size experiments (Figures 4 and 5) vary depth and width; the batch-size experiment (Figure 6) varies the batch size on the fully connected networks at depths two and four.

## Remarks

- The source writes the batch size `b` and the parameters `w`; the quote keeps them.
- The finding is a measurement of the tail of the distribution of the gradient noise at the current parameters along the run, not of a stationary distribution: the source reports that the tail index moves through training, falling rapidly in the first iterations to a minimum at which the process makes a jump and the accuracy suddenly decreases, and settling afterwards (Section 4, Figure 7).
- The source trains on MNIST, CIFAR-10 and CIFAR-100 with cross-entropy and linear hinge losses and three seeds, and reports that the choice of loss and of initialization makes no significant difference (Section 4); the statement names the three data sets. The tail index is measured at the parameters of the run, not at an endpoint, and the source does not report a regime limit.
- The batch-size experiment (Figure 6) was run on the fully connected networks at depths two and four: the tail index "stays almost the same" at depth two and "moves in a small interval" at depth four (lines quoted in the source, Section 4).
- The estimate assumes the noise is stable; its consistency theorem is for samples from a stable law, and the source verifies the estimator on synthetic stable samples rather than proving the gradient noise is stable.
- The same paper invokes the generalized central limit theorem to argue that the noise of the batch average converges to a stable law instead of a Gaussian, and reads the heavy tails as the reason a Levy-driven dynamics can leave narrow minima by jumps; the metastability theorems behind that reading are for the continuous-time process, which the source lists as an open problem.