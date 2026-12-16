---
type: assumption
summary: "The classifiers are fully connected, convolutional or recurrent networks, including named vision backbones on MNIST-CIFAR."
axis: architecture
source: "[[shah2020pitfalls]]"
locator: "Section 4.2 and Appendix B"
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]", "[[Recurrent networks]]"]
review: draft
---

The models tested are one- and two-layer fully connected networks, one- and two-layer convolutional networks with filters of size $7\times 7$, one- and two-layer GRUs on the synthetic data, and MobileNetV2, GoogLeNet, ResNet50 and DenseNet121 on MNIST-CIFAR.

```quote
We use fully-connected (FCNs), convolutional (CNNs), and sequential neural networks (GRUs [15]) on synthetic datasets.
[...]
On MNIST-CIFAR, we train MobileNetV2 [60], GoogLeNet [70], ResNet50 [27] and DenseNet121 [32].
```

## Remarks

The widths, depths and filter counts of the smaller synthetic models are listed in Appendix B; they vary across the experiments in Appendix C.
