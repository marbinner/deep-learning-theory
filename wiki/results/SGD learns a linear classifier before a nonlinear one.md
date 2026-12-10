---
type: result
summary: On binary image and synthetic tasks, the early performance of an SGD-trained network is almost entirely explained by a linear classifier, and the correlation persists after it fits the training set.
rigor: empirical
provenance: published
source: "[[nakkiran2019sgd]]"
locator: "Section 3, Results and Discussion"
assumes: ["[[CIFAR-10]]", "[[Binary MNIST task]]", "[[High-dimensional sinusoid task]]", "[[Binary classification task]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]", "[[Uniform Xavier initialization]]", "[[No explicit regularization]]"]
unreported: [regime]
shows: ["[[Simplicity-to-complexity learning order]]"]
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
review: draft
---

On four binary classification tasks — binary MNIST, two binary groupings of CIFAR-10, and a synthetic task whose label is the sign of a linear function plus a sinusoid of a Gaussian input — the source trains a convolutional network for the image tasks and a two-layer multilayer perceptron for the synthetic one, with stochastic gradient descent and the cross-entropy loss. It compares the network after $t$ steps with a linear classifier fitted to the data.

In the first phase of training, up to the first step at which the network's performance reaches that of the linear classifier, almost all of the network's mutual information with the label is also shared with the linear classifier: conditioning on the linear classifier removes most of it. The source reads this as the network learning a linear model first, and it reports that one can often pick the linear classifier so that its performance is close to that of the best linear classifier for the distribution. After that step, the correlation between the network and the linear classifier stays roughly constant while the network continues to fit the training set, so the network does not forget the linear classifier it learned first.

```quote
During the first phase of training, $\mu_{Y}(F_{t};L)$ is close to $I(F_{t};Y)$
thus, most of the performance of $F_{t}$
can be attributed to $\ell$. [...] In the following epochs, for $t>T_{0}$, $\mu_{Y}(F_{t};L)$ plateaus around $I(L;Y)$.
This means that $F_{t}$ retains its correlation with $L$, which keeps explaining as much of $F_{t}$’s generalization performance as possible.
```

## Method

The four tasks are binary MNIST (digits $0$ to $4$ against $5$ to $9$), CIFAR-10 animals against objects, CIFAR-10 first five classes against last five, and a synthetic task whose label is the sign of $\langle w, x \rangle + \sin \langle w', x \rangle$, with $x$ standard Gaussian in $\mathbb{R}^{100}$ and $w'$ orthogonal to $w$. The image tasks use a convolutional network with four convolutional layers of 32 filters of size $3 \times 3$, max-pooling after the first two, and two dense layers of 2000 units; the synthetic task uses a two-layer MLP with 256 units per layer. Both use ReLU activations and a sigmoid output. Training is vanilla SGD without regularization (no weight decay, no dropout), with batch size 32 for the MLPs and 64 for the CNNs, learning rate $0.01$ for the MLPs and $0.001$ for the CNNs, and the uniform Xavier initialization. The linear reference classifier is fitted by SGD with the logistic loss; for the CIFAR-10 first-five-against-last-five task, where many linear classifiers perform similarly, it is fitted to the outputs of the network at the end of the first phase. Mutual information is estimated from the empirical distribution on the test set. Each experiment is repeated ten times with random initialization.

## Remarks

- The source's measure is the *performance correlation* of the network and the linear classifier, the part of the network's mutual information with the label that the linear classifier also carries. It is not the accuracy of the linear classifier, and the network's decision boundary need not be linear: the source states that there often exists a linear classifier that agrees with the network's predictions, not that the network is linear.
- The source reports the same qualitative behaviour on all four tasks. The result is an observation about these tasks and architectures, not a theorem about every network trained by stochastic gradient descent.
