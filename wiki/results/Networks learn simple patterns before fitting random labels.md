---
type: result
summary: With partially random labels, a network reaches its best validation accuracy before it fits the training set, and its decision boundary becomes more complex as it starts fitting the noise.
rigor: empirical
provenance: published
source: "[[arpit2017closer]]"
locator: "Sections 4.1 and 4.2"
about: ["[[Memorization of random labels]]", "[[Simplicity bias]]"]
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
review: draft
---

When a training set contains both real and random labels, the network learns the real patterns first. On MNIST and CIFAR-10 with 20% to 80% of the labels replaced by random labels, the network reaches its maximum accuracy on the clean validation set before its training accuracy becomes high; the validation accuracy then falls as the network fits the random labels.

The complexity of the learned function grows over the same range. The paper measures it by the *critical sample ratio*: the fraction of points for which there is a point within a box of radius $r$ in the $\ell_\infty$ norm whose predicted class differs. The ratio is higher for noisier training sets and rises as the network moves from fitting the real labels to fitting the noise, which the authors interpret as the network learning a more complex decision boundary for the noise.

## Method

The experiments use two-layer multilayer perceptrons on MNIST and small AlexNet-style convolutional networks on CIFAR-10. A fraction of the training labels is replaced by uniformly random labels, and the training and validation accuracies are recorded throughout training. The critical sample ratio is computed on the validation set with a box radius of $0.3$ on the $0-255$ pixel scale. For each validation point, an adversarial point is searched for with Langevin dynamics applied to the fast gradient sign method; the search is described in Algorithm 1 of the paper. The same measurements are reported for noise added to the inputs instead of the labels.

> [!notation]
> - $r$ — the radius of the box within which a point that changes the predicted class is searched for.

## Remarks

- The authors report that different values of $r$ did not change the conclusions qualitatively.
- The paper also reports that the critical sample ratio increases gradually during training on real data, random inputs and random labels, and then stabilizes. Its point is that the ratio is higher for noisier data at every stage.