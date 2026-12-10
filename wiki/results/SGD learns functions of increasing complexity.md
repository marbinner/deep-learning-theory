---
type: result
summary: On a binary CIFAR-10 task, classifiers of two, four and six convolutional layers explain the network's performance in succession as training proceeds, which the authors read as learning functions of increasing complexity.
rigor: empirical
provenance: published
source: "[[nakkiran2019sgd]]"
locator: "Section 4, Results and Discussion"
assumes: ["[[CIFAR-10]]", "[[Binary classification task]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]", "[[Uniform Xavier initialization]]", "[[No explicit regularization]]"]
unreported: [regime]
shows: ["[[Simplicity-to-complexity learning order]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On the binary CIFAR-10 task that separates the first five classes from the last five, the source trains an 18-layer pre-activation residual network to above 90% accuracy. It then trains reference classifiers with two, four and six convolutional layers on the labels that the trained network gives to the training set, and measures how much of the network's performance each reference classifier explains at every step of training.

The measures separate into phases. At the start, all three reference classifiers explain almost all of the network's performance; each in turn plateaus as training proceeds, so the classifier that still explains the new performance becomes deeper. The mutual information between each reference classifier and the label stays flat while the network continues to fit the training set, so the network does not forget the simpler classifiers. The source presents this as evidence for its conjecture that SGD learns functions of increasing complexity, with complexity measured by the number of convolutional layers, and it reports that the phase separation is less clear for the four- and six-layer reference classifiers than for the two-layer one.

```quote
Our results are illustrated in Figure 9. We can see a separation in phases for learning, where all curves $\mu_{Y}(F_{t};G_{i})$ are initially close to $I(F_{t};Y)$, before each successively plateaus as training progresses. Moreover, note that $I(G_{i};Y)$ remains flat in the overfitting regime for all three $i$, demonstrating that SGD does not “forget” the simpler functions as stated in Claim 2.
```

## Method

The network is an 18-layer pre-activation ResNet trained on the binary CIFAR-10 task with SGD without regularization (no weight decay, no dropout), momentum $0.9$, batch size $128$ and learning rate $0.01$. The reference classifiers are convolutional networks made of the first two, four and six layers of the trained network, trained by SGD on the predictions of the trained network on the training set. For each reference classifier the source reports the performance correlation between the network at step $t$ and the reference classifier, and the mutual information between the reference classifier and the label, against the training step. The same comparison is made against a random classifier with the same accuracy as each reference classifier.

## Remarks

- The complexity in this result is the number of convolutional layers of the reference classifier. The source says that this may not be the right measure of complexity, and that the correct measure may depend on the data distribution, the architecture and the initialization.
- The phase separation is less clear for the four- and six-layer reference classifiers. The source suggests that training a larger reference model on the outputs of the trained network may not recover the best simple classifier, and that the number of layers may not be a perfect approximation to simplicity.
- The statement is an observation on one binary task and one architecture family. The general claim is a conjecture of the source, not a theorem.
