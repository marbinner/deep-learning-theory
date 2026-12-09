---
type: result
summary: On CIFAR-10, scaling up the output of VGG-11 or ResNet-18 until training becomes lazy lowers the test accuracy far below that of the ordinary network.
rigor: empirical
provenance: published
source: "[[chizat2019lazy]]"
locator: "Section 3.2 and Figure 3"
frameworks: ["[[Neural tangent kernel]]"]
review: draft
---

On CIFAR-10, multiply the output of VGG-11 or ResNet-18 by a scale $\alpha$ and train the scaled model. As $\alpha$ grows from 1 to $10^7$, the test accuracy falls and then reaches a plateau, and a measure of the stability of the activations indicates that the large-$\alpha$ models are in the linearized regime. At $\alpha = 10^7$, the widened linearized models reach 61.7% (VGG-11) and 56.7% (ResNet-18) test accuracy, against 89.7% and 91.0% for the same widened architectures at $\alpha = 1$. The authors report that the linearized models do not reach the accuracy of classical linear methods on the same data.

> [!notation]
> - $\alpha$ — the scale of the output: the factor by which the output of the model is multiplied before the loss is applied.

## Method

The first experiment scales the output of VGG-11, trained by mini-batch SGD with momentum 0.9, a learning rate decayed at each epoch, no batch normalization, and a centred model that subtracts the output at initialization; the squared loss is divided by $\alpha^2$ and training lasts 70 epochs, which is when the $\alpha = 1$ model reaches a plateau. The second experiment widens VGG-11 (8 times the channels) and ResNet-18 (7 times), scales their output by $\alpha = 10^7$, and trains them with the cross-entropy loss divided by $\alpha^2$ until the test accuracy stabilizes. Accuracy is read after training.

## Remarks

- The accuracy degradation is observed on two architectures and one dataset; it is evidence that a lazy convolutional network is a weak model, not a theorem that every network trained in the lazy regime is worse.
- The authors check that a large $\alpha$ makes the differential of the model nearly constant, which is their criterion for lazy training (Section 1.2).
