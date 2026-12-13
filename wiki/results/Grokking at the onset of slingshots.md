---
type: result
summary: Without explicit regularization, grokking on algorithmic tasks with adaptive optimizers occurs at the onset of cyclic phases of weight-norm growth and plateau, and disappears when the cycles are suppressed.
rigor: empirical
provenance: published
source: "[[thilak2022slingshot]]"
locator: "Sections 3.1 and 3.2"
about: ["[[Grokking]]"]
supports: ["[[The adaptive denominator makes the last-layer norm growth stall at high curvature]]"]
review: draft
---

Consider a two-layer transformer with width 128 and four attention heads, trained on modular division with a random fraction of the equations, with Adam, learning rate 0.001, weight decay zero and minibatches of 512, at the decay rates and the denominator constant of [[Adam]]. After training accuracy reaches one, the norm of the last layer's weights alternates between phases of rapid growth and plateaus. At each transition from growth to plateau the training loss spikes, the features of the first and second transformer layers change rapidly, and validation accuracy can rise. The paper calls a full cycle from growth to plateau a **slingshot**.

Raising the constant of [[Adam]] in the denominator of the update removes the cycles and grokking does not occur; with SGD no cycles are observed. The paper reports the coincidence on algorithmic data, and states generally that without explicit regularization grokking almost always happens in the presence of slingshots. For MLPs and deep linear networks on CIFAR-10 it reports slingshot stages and no grokking, and for an MLP on synthetic data it reports generalization late in training with Adam.

## Method

The main experiment uses a two-layer transformer of width 128 with four attention heads, about 450,000 parameters, trained on the modular division task of [[Grokking of transformers on binary operation tasks]] with Adam, learning rate 0.001, weight decay zero, a linear learning-rate warmup for the first 10 steps and minibatches of 512. The last-layer weight norm, the training and validation losses and accuracies, and the relative change of the features of each transformer layer are recorded. The constant $\xi$ that [[Adam]] adds to the denominator of the update is varied over $10^{-8}$, $10^{-7}$ and $10^{-5}$ in the division experiment with Adam (Figure 4) and on the algorithmic datasets with AdamW (Figure 5). The paper also reports that no cycles are seen with Adagrad, with SGD or with SGD with momentum, and cycles with RMSProp on a six-layer linear model, where they are absent with full-batch gradient descent. Its other experiments are a vision transformer on subsets of CIFAR-10, a VGG11-like convolutional network with and without batch normalization, a six-layer fully connected network and a six-layer deep linear network on 200 samples of CIFAR-10, and a four-layer fully connected network on a synthetic dataset.

## Remarks

The mechanism is an empirical observation and the paper does not derive it from the update rule. It reports that weight decay, or normalizing the features and the classifier weights, gives comparable generalization without the cycles, so the cycles are not needed for generalization. The claim is about settings without explicit regularization, and the authors say the effect is not predicted by existing convergence theory for adaptive optimizers.
