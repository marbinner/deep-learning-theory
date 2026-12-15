---
type: assumption
summary: The convolutional and dense layers of the convolutional network for CIFAR-10 and CIFAR-100 are drawn from a LeCun normal initializer; the source does not report the multilayer perceptron initialization.
axis: initialization
source: "[[li2025optimal]]"
locator: "Appendix C.3"
review: draft
---

The weights of both the convolutional and dense layers of the convolutional network used for CIFAR-10 and CIFAR-100 are initialized with a LeCun normal initializer. For Fashion-MNIST the source describes a multilayer perceptron but does not state its initialization.

```quote
The weights of both convolutional and dense layers were initialized with LeCun normal initializers.
```

## Remarks

- The source gives the initializer in the paragraph on the convolutional network for CIFAR-10 and CIFAR-100; the following paragraph describes the multilayer perceptron for Fashion-MNIST without stating its initialization (Appendix C.3). The appendix also does not give the variance of the initializer and records it only by its name.
