---
type: result
summary: On CIFAR-10, the plain convolutional networks of 20, 32, 44 and 56 layers show a higher training error when going deeper, and the network of 110 layers has an error above 60% that the source does not display.
rigor: empirical
provenance: published
source: "[[he2016deep]]"
locator: "Section 4.2, Figure 6 left"
uses: ["[[Residual connection]]"]
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization, regime]
architectures: ["[[Convolutional networks]]"]
about: ["[[Residual connections]]"]
supports: ["[[Deep plain networks have exponentially low convergence rates]]"]
review: draft
---

Train a plain convolutional network — a stack of convolution, batch normalization and rectified linear layers with no shortcut anywhere — on [[CIFAR-10]] with [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]], and go deeper: the plain networks of 20, 32, 44 and 56 layers "exhibit higher training error when going deeper" (Figure 6, left of the source). The error of a plain network of 110 layers is higher than $60\%$, which Figure 6 does not display, and Figure 1 of the source shows the same rise on one pair of them, the 20- and the 56-layer network, where the deeper one has the higher training error and thus the higher test error.

This is the degradation problem. It is not overfitting: the deeper network fits the training set worse, and the solution space of the shallower network is a subspace of its own, since the added layers can be set to the identity mapping ([[he2016deep]], Section 1). The source argues that it is not vanishing gradients either, because its plain networks have batch normalization and its backward gradients have healthy norms, and it says the reason "will be studied in the future" (Section 4.1). The same observation on [[ImageNet]], at 18 and at 34 layers, is [[A plain convolutional network of 34 layers has a higher training error than one of 18 on ImageNet]].

```quote
Fig. 6 (left) shows the behaviors of the plain nets. The deep plain nets suffer from increased depth, and exhibit higher training error when going deeper. [...] Unexpectedly, such degradation is not caused by overfitting, and adding more layers to a suitably deep model leads to higher training error.
```


## Method

The models are the plain nets of Figure 3 (middle) of the source with $k = 3, 5, 7, 9$ blocks, so 20, 32, 44 and 56 layers, trained for 64,000 iterations at a mini-batch size of 128 on two GPUs, with a learning rate starting at 0.1 and divided by 10 at 32k and 48k iterations, momentum 0.9, weight decay 0.0001, no dropout and the augmentation of the source. The errors of the comparison are read off Figure 6 (left) and Figure 1 of the source; Figure 6 (left) does not display the curve of plain-110, whose error the caption gives only as higher than $60\%$.

## Remarks

- The finding is a measurement on four architectures on one data set, at one schedule of hyperparameters. The source reports no confidence intervals for it; the run it repeats is the ResNet-110 of [[A 1202-layer residual network fits CIFAR-10 without optimization difficulty]].
- The source's own explanation is a conjecture and is filed as [[Deep plain networks have exponentially low convergence rates]]; it rules out vanishing gradients by argument and not by measurement of a quantity that would decide it.
- The target of both networks is the class of the image and the initialization is the one the source adopts from earlier work; neither is a condition the source states, so both are listed as unreported. Both models are trained with batch normalization and a weight decay, so this is not a statement at [[No explicit regularization]].