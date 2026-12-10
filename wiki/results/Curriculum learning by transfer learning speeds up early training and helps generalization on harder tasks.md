---
type: result
summary: On CIFAR-100 subsets and STL-10, with large and small convolutional networks, a curriculum ranked by a transfer classifier always sped up early training and improved final accuracy only on the harder tasks.
rigor: empirical
provenance: published
source: "[[weinshall2018curriculum]]"
locator: "Section 3.2, Results"
assumes: ["[[CIFAR-100]]", "[[Cross-entropy loss]]", "[[L2 regularization (definition)]]", "[[Training with SGD or Adam]]"]
unreported: [initialization]
about: ["[[Curriculum learning]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On subsets of [[CIFAR-100]] and on STL-10, with a large and a small [[Convolutional networks|convolutional network]] trained on the [[Cross-entropy loss|cross-entropy loss]] with [[L2 regularization (definition)|L2 regularization]] and dropout, by [[Training with SGD or Adam|stochastic gradient descent or Adam]], the paper ranks the training examples by the margin of an SVM trained on the penultimate-layer representation of a pre-trained network, and presents them with a fixed or an adaptive schedule. Under this curriculum, training was faster at the beginning in every setting the paper reports. The final test accuracy improved over no curriculum only when the task was relatively difficult: the small network on a CIFAR-100 subset improved, while the large network on the same subset converged to the same final performance, and across three CIFAR-100 subsets the improvement in final accuracy was larger for the harder ones.

```quote
We always saw faster learning at the beginning of the training process, while lower generalization error was seen only when the task was relatively difficult.
```

## Method

The paper trains on CIFAR-100 subsets of five classes (two hard subsets, each the five member classes of one super-class, and one easier subset of five well-separated classes) and on STL-10. The large network has four blocks of two convolutional layers with ELU activations and max pooling, followed by a fully connected layer, for 1,208,101 parameters; the small network has three hidden layers and 4,557 parameters. Both use dropout and L2 regularization, and either SGD or Adam, on the cross-entropy loss. The curriculum is compared with no curriculum, a control curriculum with a random ranking, and an anti-curriculum. The comparisons are shown as learning curves over training time, with the test accuracy on the target distribution (Section 3.2, Figures 3 and 4).

## Remarks

- The difficulty ranking is not the [[Ideal difficulty score|ideal difficulty score]]: it is the margin of an SVM on a transferred representation, which the paper describes as an approximation to the ideal ranking (Section 3.1).
- The paper reports that the curriculum is least affected by excessive regularization, although too much regularization always harms performance (Section 3.2).
- The initialization is not reported; the result lists it under `unreported`.
