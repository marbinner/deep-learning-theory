---
type: assumption
summary: "Contrastive models are trained with stochastic gradient descent using the LARS optimizer and square-root learning-rate scaling, with batch size 1024 on the image-scale experiments."
axis: algorithm
source: "[[chen2021intriguing]]"
locator: "Section 4.2 and Appendix A.1"
review: draft
---

Training uses stochastic gradient descent with the LARS optimizer and learning rate scaled as the square root of the batch size. The ImageNet-scale and MultiDigits experiments use batch size $1024$; the CIFAR-10 setup in Appendix A.1 uses $128$ unless stated.

```quote
We use a square root learning rate scaling with batch size with a LARS optimizer [21], i.e., $\mathrm{LearningRate}=0.075\times\sqrt{\mathrm{BatchSize}}$ for ImageNet and $\mathrm{LearningRate}=0.2\times\sqrt{\mathrm{BatchSize}}$ for CIFAR-10.
[...]
A batch size of 128 is used for CIFAR-10, and 1024 is used for ImageNet.
[...]
Batch size of 1024 and 2-layer projection head is used.
```

## Remarks

The source says different batch sizes and projection-head depths have negligible influence on the ImageNet-versus-MNIST trade-off in DigitOnImageNet. The result note reports the qualitative suppression effect across these settings.
