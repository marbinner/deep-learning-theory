---
type: result
summary: Without explicit regularization, grokking on algorithmic tasks with adaptive optimizers occurs at the onset of cyclic phases of weight-norm growth and plateau, and disappears when the cycles are suppressed.
rigor: empirical
provenance: published
source: "[[thilak2022slingshot]]"
locator: "Sections 3.1 and 3.2"
about: ["[[Grokking]]"]
review: draft
---

Consider a two-layer transformer with width 128 and four attention heads, trained on modular division with a random fraction of the equations, with Adam, learning rate 0.001, weight decay zero, $\beta_1 = 0.9$, $\beta_2 = 0.98$, $\varepsilon = 10^{-8}$ and minibatches of 512. After training accuracy reaches one, the norm of the last layer's weights alternates between phases of rapid growth and plateaus. At each transition from growth to plateau the training loss spikes, the features of the first and second transformer layers change rapidly, and validation accuracy can rise. The paper calls a full cycle from growth to plateau a **slingshot**.

Increasing $\varepsilon$ removes the cycles and grokking does not occur; with SGD no cycles are observed. The paper reports the same coincidence for MLPs, transformers and deep linear networks on algorithmic data, CIFAR-10 and synthetic data, and concludes that without explicit regularization grokking almost always happens at the onset of a slingshot.

> [!notation]
> - $\beta_1$ — the decay rate of the first moment of the gradient in the optimizer.
> - $\beta_2$ — the decay rate of the second moment of the gradient in the optimizer.
> - $\varepsilon$ — the constant added to the denominator of the adaptive update.

## Method

The main experiment uses a two-layer transformer of width 128 with four attention heads, about 450,000 parameters, trained on the modular division task of [[Grokking of transformers on binary operation tasks]] with Adam, learning rate 0.001, weight decay zero and minibatches of 512. The last-layer weight norm, the training and validation losses and accuracies, and the relative change of the features of each transformer layer are recorded. The adaptive constant $\varepsilon$ is varied over $10^{-8}$, $10^{-7}$ and $10^{-5}$, and the same experiment is repeated with AdamW, RMSProp, Adagrad and SGD, with MLPs and deep linear networks, on CIFAR-10 and on synthetic Gaussian data.

## Remarks

The mechanism is an empirical observation and the paper does not derive it from the update rule. It reports that weight decay, or normalizing the features and the classifier weights, gives comparable generalization without the cycles, so the cycles are not needed for generalization. The claim is about settings without explicit regularization, and the authors say the effect is not predicted by existing convergence theory for adaptive optimizers.
