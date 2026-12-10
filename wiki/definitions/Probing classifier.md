---
type: definition
kind: procedure
summary: A classifier trained on a model's internal representations to predict a property of the input, fitted after the model and changing no parameter of it.
axis: algorithm
source: "[[belinkov2022probing]]"
locator: "Section 2"
review: draft
---

A **probing classifier**, or **probe**, is a classifier $\psi$ that predicts a property $z$ of an input $x$ from a representation $h$ of that input alone. The representation is the output $h = f_l(x)$ of layer $l$ of a model $f$ that was trained on another task, and $\psi$ is fitted to pairs $(h_i, z_i)$ of representations and properties of a probing sample, after $f$ is trained and without changing any parameter of $f$.

```quote
On the surface, the probing classifiers idea seems straightforward. We take a model that was trained on some task, such as a language model. We generate representations using the model, and train another classifier that takes the representations and predicts some property. [...] We use $f_{l}(x)$ to refer more generally to any intermediate output of $f$ when applied to $x$ [...] A probing classifier $g:f_{l}(x)\mapsto\hat{z}$ maps intermediate representations to some property $\hat{z}$, which is typically some linguistic feature of interest. [...] The classifier $g$ is trained and evaluated on some annotated dataset $\mathcal{D}_{P}=\{x^{(i)},z^{(i)}\}$, and some performance measure $\textsc{Perf}(g,f,\mathcal{D}_{O},\mathcal{D}_{P})$ (e.g., accuracy) is reported.
```

> [!notation]
> - $\psi$ — the probing classifier: the function from representations to properties.
> - $h$ — the representation of an input at a layer of the model being probed, $h = f_l(x)$.
> - $z$ — the property of an input that the probe is trained to predict; $z_i$ is the property of the $i$-th input.

## Remarks

The probe is fitted on the representations of a model that is held fixed, so its accuracy is a property of the pair of the representation and the probe, not of the model alone. A linear probe is one whose output is a softmax of an affine function of $h$; it is the common case.

This is not [[Linear probing (definition)|linear probing]] in the sense of transfer learning, where a linear head is fitted to a downstream label on frozen pretrained features; the two procedures fit a linear model to fixed features, but the features and the question differ. The source writes `f_l(x)` for the representation and `g` for the probe; this note writes $h$ for the representation and $\psi$ for the probe.

The property $z$ is not the label $y$ of the original task in general: a sentiment model can be probed for part-of-speech tags.