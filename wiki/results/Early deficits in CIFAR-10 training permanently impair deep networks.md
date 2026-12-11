---
type: result
summary: A deep convolutional network trained on CIFAR-10 with an early blur deficit keeps the impaired accuracy unless the blur is removed within the first 40 to 60 epochs, when the final error can be up to three times the baseline error.
rigor: empirical
provenance: published
source: "[[achille2017critical]]"
locator: "Section 2 and Figure 1"
assumes: ["[[CIFAR-10]]", "[[Early blur deficit in CIFAR-10 training]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]", "[[Learning rate annealed by a constant factor each epoch]]"]
unreported: [initialization, regime]
shows: []
quantity: []
uses: []
models: []
architectures: ["[[Convolutional networks]]"]
review: draft
---

A convolutional network (an All-CNN trained with [[Stochastic gradient descent (definition)|stochastic gradient descent]], the [[Cross-entropy loss|cross-entropy loss]] and a [[Learning rate annealed by a constant factor each epoch|learning rate annealed by a constant factor each epoch]]) trained on [[CIFAR-10]] under an [[Early blur deficit in CIFAR-10 training|early blur deficit]] shows a critical period: if the deficit is not removed within the first 40 to 60 epochs, the final test error is severely decreased compared with the baseline, up to a threefold increase in error; if it is removed within that window, the network recovers. The window is not an artifact of one architecture or optimizer: the same effect appears on MNIST with a fully connected network and on CIFAR-10 with a ResNet-18, with a constant learning rate and with Adam, and it grows with the depth of the convolutional network. Deficits that leave the low-level statistics of the images intact — a vertical flip of the images, a permutation of the output labels — leave no lasting effect: the network recovers its baseline accuracy once the deficit is removed.

```quote
We can readily observe the existence of a critical period: If the blur is not removed within the first 40-60 epochs, the final performance is severely decreased when compared to the baseline (up to a threefold increase in error).
```

## Method

The source trains an All-CNN on CIFAR-10 with stochastic gradient descent, a batch size of 128, a learning rate starting from 0.05 and decaying by a factor of 0.97 at each epoch, and weight decay 0.001 (Appendix A.1). For the first $t_0$ epochs every training image is downsampled to $8 \times 8$ and upsampled back to $32 \times 32$ by bilinear interpolation; afterwards training continues on the uncorrupted data for 160 more epochs, so that the network sees the same number of clean images as the control run. The final test accuracy is plotted against $t_0$ (Figure 1). The deficits that leave no lasting effect are a vertical flip of the images and a permutation of the output labels; the noise deficit replaces the images by random noise. The depth dependence is measured by adding convolutional layers to the All-CNN, and the optimizer and schedule dependences by a ResNet-18 with a constant learning rate and by Adam (Figures 2 and 3).

## Remarks

- The evidence is empirical: the source states no theorem, and the numbers it reports are the final test accuracies of the runs it shows.
- The source reads the window as the time during which the network is still plastic, and tracks it with the trace of the Fisher information matrix of the weights, which rises rapidly and then falls while the test accuracy keeps improving (Section 3); that reading is an interpretation of the traces, not a proved account of the deficit experiments.
- The source also reports that a sensory-deprivation-like deficit, in which the image is replaced by random noise, causes a deficit but a less severe one than the blur.