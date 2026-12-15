---
type: result
summary: On MNIST and CIFAR-10, with several architectures and losses, the low-frequency part of the target is fitted before the high-frequency part.
rigor: empirical
provenance: published
source: "[[xu2020frequency]]"
locator: "Sections 2 to 4"
uses: ["[[Frequency of a function]]", "[[Spectral error at a frequency]]"]
review: draft
---

On image classification tasks, the low-frequency part of the target is fitted before the high-frequency part.

```quote
Frequency Principle: DNNs often fit target functions from low to high (response) frequencies during the training process. [...] One can easily observe that DNNs capture low frequencies first and gradually capture higher frequencies. Clearly, this behavior is consistent with the F-Principle. [...] In all cases, the relative error of the low-frequency part [...] much faster than that of the high-frequency part. Therefore, as analyzed above, the low-frequency part converges faster than the high-frequency part.
```

- On a one-dimensional target that is the sum of a sine at the base frequency and its third and fifth harmonics, a tanh network reduces the relative error at the lowest frequency first, then at the next, then at the highest.
- On MNIST and CIFAR-10, the relative error of the low-frequency part of the output falls faster than that of the high-frequency part. The experiments use a fully connected tanh network on MNIST, a small ReLU convolutional network on CIFAR-10, and VGG16 on CIFAR-10; the losses are mean squared error and cross-entropy.
- The same ordering appears with the projection method, which follows selected frequencies along the first principal component of the inputs, and with the filtering method, which splits the target into a low-frequency and a high-frequency part by a Gaussian filter.

## Method

The one-dimensional experiment uses a tanh network with widths 1-8000-1, 201 equally spaced samples, full-batch Adam and mean squared error. For the projection method the inputs are projected onto the first principal component and the relative error is computed at selected frequencies of the one-dimensional transform. For the filtering method the target is convolved with a Gaussian of variance chosen to define the cut-off, and the relative errors of the smoothed and residual parts are compared during training. The datasets are MNIST and CIFAR-10; the networks are as listed above and are trained from scratch.

## Remarks

The paper calls the observation the *frequency principle*, or F-Principle, and says it was found independently of [[rahaman2019spectral]], whose ReLU analysis generalizes the tanh one.