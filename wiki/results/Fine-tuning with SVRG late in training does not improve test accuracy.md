---
type: result
summary: On ImageNet, switching from SGD with momentum to SVRG after 0, 20, 40, 60 or 80 epochs of ResNet-50 training, or at 60 or 80 epochs of DenseNet-169 training, does not improve test accuracy over the SGD-only baseline.
rigor: empirical
provenance: published
source: "[[defazio2019ineffectiveness]]"
locator: "Section 9, Figure 6"
assumes: ["[[ImageNet]]", "[[Stochastic variance reduced gradient]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization, objective, regime]
architectures: ["[[Convolutional networks]]"]
about: ["[[Variance reduction in deep learning]]"]
review: draft
---

On [[ImageNet]], the source trains a standard ResNet-50 with [[Stochastic gradient descent with momentum|SGD with momentum]] for a fixed number of epochs and then turns on [[Stochastic variance reduced gradient|SVRG]] with momentum from epoch 0, 20, 40, 60 or 80. None of these fine-tuning intervals improves test accuracy over the SGD-only baseline. As a further check, a DenseNet-169 model fine-tuned with SVRG from 60 or 80 epochs out to 90 epochs also shows no improvement.

```quote
As we have shown that SVRG appears to only introduce a benefit late
in training, we performed experiments where we turned on SVRG after
a fixed number of epochs into training. Using the standard ResNet-50
architecture on ImageNet, we considered training using SVRG with momentum
from epoch 0, 20, 40, 60 or 80, with SGD with momentum used in prior
epochs. Figure 6 shows that the fine-tuning process
did not lead to improved test accuracy at any interval compared to
the SGD only baseline. For further validation we evaluated a DenseNet-169
model, which we only fine-tuned from 60 and 80 epochs out to a total
of 90 epochs, due to the much slower model training. This model also
showed no improvement from the fine-tuning procedure.
```

## Method

The experiment plots test accuracy against training progress in Figure 6 for ResNet-50 and DenseNet-169 on ImageNet, comparing each SVRG fine-tuning run with the SGD-only baseline (Section 9).

## Remarks

- The source motivates the experiment by its earlier observation that SVRG appears to introduce a benefit only late in training (Section 9).
- The source does not report the loss function or the initialization used in these runs.
