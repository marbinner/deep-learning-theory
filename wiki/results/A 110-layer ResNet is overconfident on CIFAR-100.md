---
type: result
summary: On CIFAR-100, a 110-layer residual network has an average confidence substantially above its accuracy, while a 5-layer LeNet has an average confidence close to its accuracy.
rigor: empirical
provenance: published
source: "[[guo2017calibration]]"
locator: "Section 1 and Figure 1"
assumes: ["[[CIFAR-100]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm, regime]
about: ["[[Calibration]]"]
review: draft
---

On CIFAR-100, a 110-layer residual network trained as in the source has an average confidence that is substantially higher than its accuracy: the network is overconfident, and it is not [[Confidence calibration|confidence calibrated]]. A 5-layer LeNet on the same data has an average confidence that closely matches its accuracy, and the source contrasts the two.

```quote
The average confidence of LeNet closely matches its accuracy, while the average confidence of the ResNet is substantially higher than its accuracy.
```

## Method

The source plots the confidence histogram and the reliability diagram of the two networks on the CIFAR-100 test set (Figure 1). The confidence of an input is the probability that the network gives to its predicted class, and the average confidence is the mean of that number over the test set; the accuracy is the fraction of the test inputs whose predicted class is the true one. The networks are a 5-layer LeNet and a 110-layer ResNet, trained with the procedures and hyperparameters of the papers that introduced them.

## Remarks

- The finding is what the source reports for these two networks on this dataset; it is not a statement about every architecture or every dataset.
- The contrast is between the probabilities the two networks attach to their predictions, not between their accuracies: the source's Figure 1 reports that the 110-layer network is the more accurate of the two.
- The networks are trained with the procedures of the papers that introduced them, and the source gives no further detail of the initialization or of the training algorithm in this experiment.
