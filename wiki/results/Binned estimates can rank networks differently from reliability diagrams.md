---
type: result
summary: On CIFAR-10, the binned estimates of expected miscalibration can be lower for ResNet and DenseNet than for LeNet, while the reliability diagrams do not seem to support the calibration of the two deeper networks to the same extent.
rigor: empirical
provenance: published
source: "[[vaicenavicius2019evaluating]]"
locator: "Section 5.2"
assumes: ["[[CIFAR-10]]"]
architectures: ["[[Convolutional networks]]"]
quantity: ["[[Expected miscalibration]]"]
unreported: [initialization, objective, algorithm, regime]
about: ["[[Calibration]]"]
review: draft
---

On CIFAR-10, the binned estimates of [[Expected miscalibration]] can be lower for ResNet and DenseNet than for LeNet, while the reliability diagrams of the same models are consistent with calibration for LeNet but do not seem to support it for the two deeper networks to the same extent. The two ways of reading the same predictions therefore rank the networks in opposite orders.

```quote
Our results exhibit the importance of the binning scheme and show that ResNet and DenseNet can have lower expected miscalibration estimates than LeNet, contrasting with the model reliability story told by the reliability diagrams.
```

## Method

The source trains LeNet, DenseNet and ResNet on CIFAR-10 in the standard way described in the literature and evaluates them with one- and two-dimensional reliability diagrams and with the binned estimate of the expected miscalibration (Section 5.2). The diagrams of LeNet cannot rule out the reliability hypothesis, while those of DenseNet and ResNet do not support it to the same extent; the binned estimates are computed for several binning schemes, and the source reports those for the different networks in Appendix D.

## Remarks

- The finding is about the estimators, not about the models alone: the source's explanation is that the binning scheme matters and that an estimate of miscalibration from a fixed partition is a different reading of the predictions from a reliability diagram.
- It is the empirical counterpart of [[Binned estimates of the calibration error are lower bounds]]: the estimate is not a neutral summary of calibration, and comparing models by it can reverse the order that the diagrams show.
