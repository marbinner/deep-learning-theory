---
type: result
summary: "In a convolutional network trained on CIFAR-10, a vertical flip of the images or a permutation of the output labels applied early in training leaves no lasting effect: after the deficit is removed the network recovers its baseline accuracy."
rigor: empirical
provenance: published
source: "[[achille2017critical]]"
locator: "Section 2 and Figure 2"
assumes: ["[[CIFAR-10]]", "[[High-level deficit in image classification training]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]", "[[Learning rate annealed by a constant factor each epoch]]"]
unreported: [initialization, regime]
shows: []
excludes: ["[[Critical learning periods]]"]
uses: []
models: []
architectures: ["[[Convolutional networks]]"]
review: draft
---

In an All-CNN trained on [[CIFAR-10]] with the [[Cross-entropy loss|cross-entropy loss]], [[Stochastic gradient descent (definition)|stochastic gradient descent]] with batch size $128$, weight decay $0.001$ and data augmentation with random translations up to $4$ pixels and random horizontal flipping, and a [[Learning rate annealed by a constant factor each epoch|learning rate annealed by a constant factor each epoch]], a [[High-level deficit in image classification training|high-level deficit]] — a vertical flip of the training images or a permutation of the output labels — applied during the early epochs does not produce a critical period: after the deficit is corrected the network quickly recovers its baseline test accuracy, and its test accuracy stays largely flat over the training times tried (Section 2 and Figure 2, left, of [[achille2017critical]]). This is in contrast with the blur deficit of [[Early deficits in CIFAR-10 training permanently impair deep networks]].

```quote
In Figure 2, we observe that DNNs are also largely unaffected by high-level deficits – such as vertical flipping of the image, or random permutation of the output labels: After deficit correction, the network quickly recovers its baseline performance.
```

## Method

The source trains an All-CNN on CIFAR-10 with stochastic gradient descent, batch size 128, cross-entropy loss, weight decay 0.001, data augmentation with random translations up to 4 pixels and random horizontal flipping, and a learning rate starting from 0.05 and annealed by a factor of 0.97 at each epoch (Appendix A.1). It applies the high-level deficit over the same early-training protocol as the blur deficit of Section 2, then trains on the uncorrupted images, and plots the final test accuracy for the high-level deficits over the training times tried (Figure 2, left). The two deficits are a vertical flip of the training images and a random permutation of the output labels.

## Remarks

- The source states the result in terms of test accuracy remaining largely flat while the deficit is present over different early windows, and the network recovering its baseline performance after correction (Section 2 and Figure 2 of the source).
- The source also reports that a white-noise deficit, in which each image is replaced by white noise, produces a deficit but a less severe one than the blur deficit and with more resources allocated to the lower layers (Section 2, Figure 2, and Appendix B, Figure 7).
