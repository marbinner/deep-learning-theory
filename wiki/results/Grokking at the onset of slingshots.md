---
type: result
summary: Without explicit regularization, grokking on algorithmic tasks with adaptive optimizers almost always occurs at the onset of cyclic phases of weight-norm growth and plateau, and is absent when the cycles are suppressed.
rigor: empirical
provenance: published
source: "[[thilak2022slingshot]]"
locator: "Sections 3.1-3.3; Appendices A, B.2 and C"
about: ["[[Grokking]]", "[[Origin of abrupt capability transitions]]"]
supports: ["[[The adaptive denominator makes the last-layer norm growth stall at high curvature]]"]
review: draft
---

Consider a two-layer transformer with width 128 and four attention heads, trained on the modular division dataset, split into training and validation sets, with [[Adam]] at the decay rates $\beta_1 = 0.9$ and $\beta_2 = 0.98$ and the denominator constant $\xi = 10^{-8}$ of the run, learning rate 0.001, weight decay zero and minibatches of 512. After training accuracy reaches one, the norm of the last layer's weights alternates between phases of rapid growth and plateaus. At each transition from growth to plateau the training loss spikes, the features of the first and second transformer layers change rapidly, and validation accuracy can rise. The paper calls a full cycle from growth to plateau a **slingshot**.

Raising the constant of [[Adam]] in the denominator of the update removes the cycles and grokking does not occur; with SGD no cycles are observed. The paper reports the coincidence on algorithmic data, and states generally that without explicit regularization grokking almost always happens in the presence of slingshots. For MLPs and deep linear networks on 200 samples of CIFAR-10 it reports slingshot stages; grokking is not reported for them, and for an MLP on synthetic data it reports generalization late in training with Adam.

```quote
We observe in Figure 2a that once classification reaches perfect accuracy on the training set, the classification layers norm exhibits a distinct cyclic behavior, alternating between rapid growth and plateau, with a sharp phase transition between phases. [...] More intriguingly, models that show signs of grokking also experience Slingshot Effects while models that do not experience Slingshot Effects do not show any signs of grokking. [...] More surprisingly, we observe that Slingshots and grokking tend to come in tandem. [...] As can be seen in Figure 5, Slingshot Effects are seen with lower values of $\epsilon$ and disappear with higher values of $\epsilon$.
```

## Method

The main experiment uses a two-layer transformer of width 128 with four attention heads, about 450,000 parameters, trained on the modular division task of [[Grokking of transformers on binary operation tasks]] with [[Adam]] at the decay rates $\beta_1 = 0.9$ and $\beta_2 = 0.98$ and the denominator constant $\xi = 10^{-8}$, learning rate 0.001, weight decay zero, a linear learning-rate warmup for the first 10 steps and minibatches of 512. The last-layer weight norm, the training and validation losses and accuracies, and the relative change of the features of each transformer layer are recorded. The constant $\xi$ that [[Adam]] adds to the denominator of the update is varied over $10^{-8}$, $10^{-7}$ and $10^{-5}$ in the division experiment with Adam (Figure 4), and is a hyperparameter of AdamW on the algorithmic datasets (Figure 5), whose text does not give its values. The paper also reports that no cycles are seen with Adagrad, with SGD or with SGD with momentum, and cycles with RMSProp on a six-layer linear model, where they are absent with full-batch gradient descent. Its other experiments are a vision transformer on subsets of CIFAR-10, a VGG11-like convolutional network with and without batch normalization, a six-layer fully connected network and a six-layer deep linear network on 200 samples of CIFAR-10, and a four-layer fully connected network on a synthetic dataset.

## Remarks

- On [[Origin of abrupt capability transitions]]: this bounds one direction of the open problem's second question — what sets the step at which the plateau ends — in its algorithmic-task setting: in a two-layer transformer on modular division trained with [[Adam]] and no weight decay, the rise of validation accuracy occurs at the onset of the cyclic weight-norm phases, and raising the denominator constant of [[Adam]] suppresses the cycles and grokking with them, so an optimizer-induced cyclic instability in the last-layer norm is a necessary-looking condition for the jump in these runs, though the paper derives no step from it.
- The mechanism is an empirical observation and the paper does not derive it from the update rule. It reports that weight decay, or normalizing the features and the classifier weights, gives comparable generalization in regimes that do not show a clear slingshot, and suggests that there are likely more efficient ways to reach similar generalization without the instability. The claim is about settings without explicit regularization, and the authors say the effect is not predicted by existing convergence theory for adaptive optimizers.
