---
type: result
summary: With 20% to 80% of the training labels random, a network reaches its best validation accuracy before it fits the training set, and its decision boundary becomes more complex as it fits the noise.
rigor: empirical
provenance: published
source: "[[arpit2017closer]]"
locator: "Sections 4.1 and 4.2"
about: ["[[Memorization of random labels]]", "[[Simplicity bias]]"]
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
review: draft
---

When a training set contains both real and random labels, the network learns the real patterns first. On MNIST and CIFAR-10, for datasets with 20% to 80% of the training labels replaced by random labels, the network reaches its maximum accuracy on the clean validation set before its training accuracy becomes high; the validation accuracy then falls as the network fits the random labels.

The complexity of the learned function grows over the same range. The paper measures it by the *critical sample ratio*: the fraction of the data-points for which there is a point within a box of radius $r$ in the $\ell_\infty$ norm whose predicted class differs. The ratio is higher for noisier training sets and rises as the network moves from fitting the real labels to fitting the noise, which the authors interpret as the network learning a more complex decision boundary for the noise.

```quote
In our next experiment, we evaluate the performance and critical sample ratio of datasets with $20\%$ to $80\%$ of the training data replaced with either input or label noise. [...] For both randX and randY datasets, the CSR is higher for noisier datasets, reflecting the higher level of complexity of the learned prediction function. [...] More significantly, for randY datasets (Figures 7(b) and 8(b)), the network achieves maximum accuracy on the validation set before achieving high accuracy on the training set. [...] Furthermore, as the model moves from fitting real data to fitting noise, the CSR greatly increases, indicating the need for more complex hypotheses to explain the noise. [...] We use a box size of 0.3, which is small enough in a 0-255 pixel scale to be unnoticeable by a human evaluator. Different values for $r$ were tested but did not change results qualitatively and lead to the same conclusions.
```

## Method

The experiments use two-layer multilayer perceptrons on MNIST and small AlexNet-style convolutional networks on CIFAR-10. A fraction of the training labels is replaced by random labels; the paper does not say how the replacement labels are drawn. The training and validation accuracies are recorded throughout training, and the critical sample ratio is measured in the validation set with a box radius of $0.3$ on the $0-255$ pixel scale. For each validation point, an adversarial point is searched for with Langevin dynamics applied to the fast gradient sign method; the search is described in Algorithm 1 of the paper. The same measurements are reported for noise added to the inputs instead of the labels: the critical sample ratio, and the final and maximum validation accuracies.

> [!notation]
> - $r$ — the radius of the box within which a point that changes the predicted class is searched for.

## Remarks

- The authors report that different values of $r$ did not change the conclusions qualitatively.
- The paper also reports that the critical sample ratio increases gradually during training on real data, random inputs and random labels, and then stabilizes. Its point is that the ratio is higher for noisier data at every stage.
- The same experiment replaces the fraction of the training data by input noise instead of label noise (`randX`), and reports the same higher critical sample ratio there; the final and maximum validation accuracies are lower for noisier datasets in both cases. The ordering — maximum validation accuracy before high training accuracy — is stated for the randY datasets only.