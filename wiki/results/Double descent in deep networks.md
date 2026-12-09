---
type: result
summary: For convolutional networks, residual networks and transformers, test error peaks near the point where the model first fits its training set, as a function of width, of training time and of sample size.
rigor: empirical
provenance: published
source: "[[nakkiran2021deep]]"
locator: "Sections 5 to 7"
supports: ["[[Generalized double descent hypothesis]]"]
about: ["[[Double descent]]"]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
review: draft
---

For convolutional networks and ResNets trained on CIFAR-10 and CIFAR-100, and for transformers trained on translation, the test error of models trained to completion behaves as follows.

- **Model size.** As a function of width, test error is distinctly different around the width at which training error first reaches approximately zero, and there is often a peak there that becomes more prominent when label noise is added. Beyond it, test error falls. Changes that move this width to larger models, such as label noise, data augmentation or more training samples, move the peak with it.
- **Training time.** For a sufficiently large model, test error as a function of the number of epochs can fall, rise and fall again.
- **Sample size.** For models near the threshold there are regimes in which training on more samples does not improve test error or makes it worse, in one setting with 4.5 times as many samples. For models far below or far above the threshold, more samples help.

```quote
We demonstrate model-wise double descent across different architectures, datasets, optimizers, and training procedures. The critical region exhibits distinctly different test behavior around the interpolation point and there is often a peak in test error that becomes more prominent in settings with label noise. [...] we observe distinct test behavior in the “critical regime”, when the number of samples is near the maximum that the model can fit.
```

## Method

The networks are ResNet18s and five-layer convolutional networks whose layer widths are $c, 2c, 4c, 8c$ for varying $c$, and six-layer encoder-decoder transformers whose embedding dimension is varied. The convolutional and residual networks are trained with cross-entropy loss, either with Adam for 4,000 epochs or with SGD for 500,000 steps. Label noise with probability $q$ means that each training label is replaced, once and for the whole of training, by a uniformly random incorrect label with probability $q$.

> [!notation]
> - $c$ — the width parameter of the convolutional networks.
> - $q$ — the probability with which a training label is replaced.

## Remarks

The authors report that they did not observe a setting in which more data hurts when training is stopped early at the best point.
