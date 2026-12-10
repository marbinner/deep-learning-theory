---
type: result
summary: On CIFAR-10, the learning rate that gives the lowest training loss of a two-hidden-layer ReLU multilayer perceptron in the maximal update parametrization is the same at width 128 and at width 8192.
rigor: empirical
provenance: published
source: "[[yang2021tensor]]"
locator: "Section 4, Figure 3"
assumes: ["[[Maximal update parametrization (definition)]]", "[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Maximal update parametrization]]"]
review: draft
---

A two-hidden-layer multilayer perceptron with ReLU activation, in the [[Maximal update parametrization (definition)|maximal update parametrization]], is trained on [[CIFAR-10]] with the [[Cross-entropy loss|cross-entropy loss]] by [[Stochastic gradient descent (definition)|stochastic gradient descent]] for 20 epochs, with the base width of the parametrization at 128. The learning rate that gives the lowest training loss at width 128 is also the one that gives the lowest at width 8192: the optimal learning rate is stable across the width.

```quote
In contrast to SP, the optimal learning rate under $\mu$P is stable. This means that, the best learning rate for a width-128 network is also best for a width-8192 network in $\mu$P — i.e. HP transfer works — but not for SP.
```

## Method

The source trains two-hidden-layer ReLU multilayer perceptrons on CIFAR-10 for 20 epochs with stochastic gradient descent and the cross-entropy loss, sweeps the learning rate for each hidden width, and plots the training loss against the learning rate (Section 3, Section 4, Figure 3). The base width of the parametrization is $m_0 = 128$, so that the parametrization coincides with the standard one at that width (Section 4, Eq. 4). The source reports that in the standard parametrization the optimal learning rate moves by about an order of magnitude as the width increases from 256 to 8192 (Section 3).

## Remarks

- The finding is about the training loss; the source says it looks only at the training loss to exclude the effect of regularization (Section 3).
- The paper reports the widths in its own notation, `n_0 = 128` for the base width; this note writes $m_0$ for the base width.
- The source also reports that the optimal learning rate is stable across width for Transformers trained with Adam on wikitext-2, and that four hyperparameters are stable on pre-LN Transformers (Section 4, Figures 1 and 4).
- The statement records the widths it was measured at; the wiki has no condition on the regime for a finite range of widths, so the regime is not recorded here.
