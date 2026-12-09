---
type: result
summary: For convolutional networks, residual networks and transformers, test error peaks near the point where the model first fits its training set, as a function of width, of training time and of sample size.
rigor: empirical
provenance: published
source: "[[nakkiran2021deep]]"
locator: "Sections 5 to 7"
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[IWSLT 2014 German-English]]", "[[WMT 2014 English-French]]", "[[Uniform label noise]]", "[[PyTorch default initialization]]", "[[Cross-entropy loss]]", "[[Adam]]", "[[Stochastic gradient descent (definition)]]"]
supports: ["[[Generalized double descent hypothesis]]"]
shows: ["[[Double descent]]"]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
review: draft
---

For convolutional networks and ResNets trained on [[CIFAR-10]] and [[CIFAR-100]], with and without [[uniform label noise]], and for transformers trained on the translation datasets [[IWSLT 2014 German-English]] and [[WMT 2014 English-French]], the test error of models trained to completion behaves as follows.

- **Model size.** As a function of width, test error is distinctly different around the width at which training error first reaches approximately zero, and there is often a peak there that becomes more prominent when label noise is added. Beyond it, test error falls. Changes that move this width to larger models, such as label noise, data augmentation or more training samples, move the peak with it.
- **Training time.** For a sufficiently large model, test error as a function of the number of epochs can fall, rise and fall again.
- **Sample size.** For models near the threshold there are regimes in which training on more samples does not improve test error or makes it worse, in one setting with 4.5 times as many samples. For models far below or far above the threshold, more samples help.

```quote
We demonstrate model-wise double descent across different architectures, datasets, optimizers, and training procedures. The critical region exhibits distinctly different test behavior around the interpolation point and there is often a peak in test error that becomes more prominent in settings with label noise. [...] we observe distinct test behavior in the “critical regime”, when the number of samples is near the maximum that the model can fit.
```

## Method

The networks are ResNet18s and five-layer convolutional networks whose layer widths are $c, 2c, 4c, 8c$ for varying $c$, and six-layer encoder-decoder transformers whose embedding dimension is varied. The convolutional and residual networks start from the [[PyTorch default initialization]] and are trained with the [[cross-entropy loss]] and a batch size of 128, either with [[Adam]] at a learning rate of 0.0001 for 4,000 epochs or with [[Stochastic gradient descent (definition)|SGD]] without momentum, at a learning rate that decays as the inverse square root of the number of steps, for 500,000 steps. Some of the experiments add data augmentation by random crops and horizontal flips. The transformers are trained for 80,000 steps on the cross-entropy of the next token with 10% label smoothing, with Adam as the optimizer; the appendix on the translation experiments names no initialization. [[Uniform label noise]] with probability $q$ replaces each training label, once and for the whole of training, by a uniformly random incorrect label with probability $q$.

The conditions that the page lists are the setups that were tried, and no experiment combines all of them: the image datasets go with the convolutional and residual networks, and the translation datasets with the transformers.

> [!notation]
> - $c$ — the width parameter of the convolutional networks.

## Remarks

The authors report that they did not observe a setting in which more data hurts when training is stopped early at the best point.
