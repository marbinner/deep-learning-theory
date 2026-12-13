---
type: result
summary: On ImageNet, a plain convolutional network of 34 layers has a higher training error than a plain network of 18 layers throughout training, although the solution space of the shallower one is a subspace of its own.
rigor: empirical
provenance: published
source: "[[he2016deep]]"
locator: "Section 4.1, Table 2 and Figure 4 left"
assumes: ["[[ImageNet]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization, regime]
architectures: ["[[Convolutional networks]]"]
supports: ["[[Deep plain networks have exponentially low convergence rates]]"]
review: draft
---

Train a plain convolutional network — a stack of convolution, batch normalization and rectified linear layers with no shortcut anywhere — on [[ImageNet]] with [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]], and go from 18 layers to 34: the training error of the deeper network is higher than that of the shallower one throughout training, and so is its top-1 error on the validation set, $28.54\%$ against $27.94\%$ (Table 2 of the source). This is the degradation problem, and it is not overfitting: the deeper network fits the training set worse, and the solution space of the shallower network is a subspace of its own, since the added layers can be set to the identity mapping ([[he2016deep]], Section 4.1).

This is the ImageNet half of the observation. The same rise of the training error with depth is reported on [[CIFAR-10]] in Section 4.2 of the source, and the shortcut that answers it is measured on both data sets by [[Identity shortcuts beat plain convolutional networks of the same depth and size on ImageNet]] and by [[Identity shortcuts beat plain networks of the same depth and size]].

```quote
The results in Table 2 show that the deeper 34-layer plain net has higher validation error than the shallower 18-layer plain net. [...] We have observed the degradation problem - the 34-layer plain net has higher training error throughout the whole training procedure, even though the solution space of the 18-layer plain network is a subspace of that of the 34-layer one.
```

## Method

The models are plain nets of 18 and 34 layers of the form of Figure 3 (middle) of the source, trained on the 1.28 million training images of [[ImageNet]] for up to $60\times10^4$ iterations at a mini-batch size of 256, with a learning rate starting at 0.1 and divided by 10 when the error plateaus, momentum 0.9, weight decay 0.0001, batch normalization after every convolution and no dropout. The errors are the top-1 errors of 10-crop testing on the 50,000 validation images (Table 2 and Figure 4 of the source).

## Remarks

- One architecture family, two depths, one data set and one schedule of hyperparameters. The source reports no confidence intervals for this comparison; the run it repeats anywhere is the ResNet-110 of [[A 1202-layer residual network fits CIFAR-10 without optimization difficulty]], on another data set.
- The source's own explanation of what it observes is a conjecture and is filed as [[Deep plain networks have exponentially low convergence rates]]; it rules out vanishing gradients by argument — its plain networks have batch normalization and its backward gradients have healthy norms — and it says the reason "will be studied in the future" (Section 4.1). It reports that tripling the iterations does not remove the degradation.
- The target of both networks is the class of the image and the initialization is the one the source adopts from earlier work; neither is a condition the source states, so both are listed as unreported. Both models are trained with batch normalization and a weight decay, so this is not a statement at [[No explicit regularization]].
