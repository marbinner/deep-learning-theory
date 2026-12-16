---
type: result
summary: On CIFAR-10, the convolutional neural tangent kernel is about five accuracy points below the corresponding finite convolutional network, and random-feature approximations of it are much worse.
rigor: empirical
provenance: published
source: "[[arora2019exact]]"
locator: "Section 5 and Table 1; Appendix B and Table 2"
assumes: ["[[CIFAR-10]]", "[[A two-class subset of CIFAR-10]]", "[[Gaussian filters at initialization]]", "[[Infinitely many channels]]", "[[Kernel regression with a fixed kernel]]", "[[Squared loss]]"]
frameworks: ["[[Neural tangent kernel]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On CIFAR-10, an 11-layer convolutional neural tangent kernel with global average pooling reaches 77.43% test accuracy, against 82.92% for the convolutional network with the same architecture. The authors report a gap of 5 to 6 accuracy points between the kernels and the finite networks. They also report that the kernel is about 10 accuracy points above the pure kernel methods that they compare with on CIFAR-10.

On a two-class subset of CIFAR-10, the exact 11-layer kernel with global average pooling reaches 95.40% accuracy, while the approximation built from random features of a randomly initialized convolutional network of the same architecture reaches 56.55%.

## Method

The kernels are computed exactly by the dynamic-programming algorithm of the source, with the kernel matrix evaluated on the training set and kernel regression fitted to the labels. The finite networks have 1024 channels and the kernels are the corresponding infinite-channel limit; the networks and kernels have equal depth, with batch normalization, data augmentation and similar training tricks turned off. The random-feature approximation uses 128 channels and takes the median over 10 draws.

## Remarks

- The 5-6 point gap is what the authors observe; they say it suggests that finite width has benefits and that the neural tangent regime cannot yet fully explain neural networks, and they leave the cause open.
- The exact kernel is more accurate than its random-feature approximation on the same data, which is why the source insists on exact computation rather than Monte Carlo estimates.
