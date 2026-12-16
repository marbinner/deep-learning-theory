---
type: assumption
summary: The LeNet-5 teacher and the LeNet-5-Half student are initialized with convolutional kernels drawn from a truncated normal distribution of standard deviation 0.1 and biases initialized with zeros.
axis: initialization
source: "[[nayak2019zero]]"
locator: "Appendix 1, Lenet-5 Architecture"
review: draft
---

In the LeNet-5 teacher and the LeNet-5-Half student of the source's experiments on MNIST and Fashion MNIST, every convolutional kernel is initialized through a truncated normal distribution with standard deviation 0.1, and every bias with zeros. The initialization is stated layer by layer in the appendix's architecture of both models, and the same initialization is used for the student of each pair.

```quote
Kernel size: 5x5x1 (initialized through truncated normal with standard deviation of 0.1) [...] Bias initialized with zeros.
```

## Remarks

- The condition is a property of the two architectures the source trains, not of the distillation itself; a result on these pairs holds under it.
- The appendix states the initialization of every kernel and bias of both nets; it does not say whether the truncated normal is re-drawn per run or shared, and whether the same holds on the CIFAR-10 pair, whose appendix gives its own architecture.