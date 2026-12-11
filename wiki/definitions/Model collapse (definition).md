---
type: definition
kind: property
summary: "A degenerative process over generations of learned generative models: generated data pollute the next generation's training set; early the tails are lost, late the model converges to a distribution little like the original."
aliases: [Model collapse (property)]
source: "[[shamailov2023curse]]"
locator: "Definition 3.1 of the preprint; Definition 2.1 of the Nature version"
about: "[[Model collapse]]"
review: draft
---

**Model collapse** is a degenerative process affecting generations of learned generative models, in which the data the models generate end up polluting the training set of the next generation; being trained on polluted data, the models mis-perceive reality. The process has two special cases: **early model collapse**, in which the model begins losing information about the tails of the distribution, and **late model collapse**, in which the model entangles the modes of the original distribution and converges to a distribution that carries little resemblance to the original one, often with very small variance.

```quote
Model Collapse is a degenerative process affecting generations of learned generative models, where generated data end up polluting the training set of the next generation of models; being trained on polluted data, they then mis-perceive reality. We separate two special cases: early model collapse and late model collapse. In early model collapse the model begins losing information about the tails of the distribution; in the late model collapse model entangles different modes of the original distributions and converges to a distribution that carries little resemblance to the original one, often with very small variance.
```

## Remarks

- The preprint of [[shamailov2023curse]] states this definition as Definition 3.1, and its text is quoted above; the Nature version states the same definition as Definition 2.1, with "often with substantially reduced variance" in place of "often with very small variance" and without the clause about entangling modes.
- The definition says what happens, not why. The sources attribute the process to compounding errors of one generation over the next: a statistical approximation error from fitting the distribution with finitely many samples, and functional errors from the model class and the learning procedure ([[shamailov2023curse]] calls them statistical approximation error, functional expressivity error and functional approximation error).
- The name is close to mode collapse in the generative-adversarial literature, where a model produces a limited set of outputs that all fool the discriminator; the source of this definition says the two are related but distinct: model collapse is a process over generations of training, mode collapse is a failure of one model's output ([[shamailov2023curse]], footnote of the preprint).
