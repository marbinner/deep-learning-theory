---
type: conjecture
summary: "With an L2 penalty a deep network can sit in a stable state that lacks a feature it could learn, and generalizes late because SGD noise needs an exponentially long time to take it over the barrier of the penalized loss."
status: open
provenance: published
source: "[[ersoy2026noise]]"
locator: "Abstract; Sections 2.1, 4.1 and 5"
assumes: ["[[L2 regularization (definition)]]", "[[Stochastic gradient descent (definition)]]"]
explains: ["[[Grokking]]"]
about: ["[[Grokking]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Train a deep network by [[Stochastic gradient descent (definition)|SGD]] with an [[L2 regularization (definition)|L2 penalty]]. Below a critical strength of the penalty, a state that has learned a feature and a state that lacks it are both local minima of the penalized loss. Below a second, smaller strength the state with the feature has the lower penalized loss of the two. A network that is in the state without the feature then stays there until the noise of SGD takes it over the barrier between them. The mean waiting time $\tau$ grows as

$$\log \tau = \log \tau_0 + \frac{\Delta}{T}, \qquad T \propto \frac{\eta}{B} .$$

The jump is abrupt and comes after a long plateau, and this is one mechanism of grokking. A task with several features can have one such jump for each.

```quote
We propose a candidate mechanism for grokking: noise-activated escape from metastable states created by first-order phase transitions in L2-regularised deep networks. [...] a model initialised in a low-accuracy phase remains there until SGD noise drives it across an energy (loss) barrier into the globally optimal phase.
```

> [!notation]
> - $\tau$ — the mean time that the network spends in the state without the feature.
> - $\tau_0$ — a time scale that does not depend on the noise.
> - $\Delta$ — the effective height of the barrier between the two states.
> - $T$ — the effective temperature of SGD, in proportion to the learning rate over the batch size.

## Remarks

- Strength. The title of the source says that this explains grokking in deep networks. Its conclusion calls it a candidate mechanism, and this note states that. The source adds that what is called grokking may be several different phenomena (Section 4.2).
- What is derived. In a deep linear network with at least three layers of weights and balanced layers, the penalized loss splits into one function for each singular value of the network. Below the critical strength each has a local minimum at zero, another one away from zero, and a barrier between them. The strength at which the two have the same loss lies strictly below the critical one. With two layers there is no such barrier (Section 2.1 and Appendices C and D).
- What is measured. Only a linear network with two modes: [[A deep linear network started without one of its modes learns it abruptly after thousands of epochs of SGD|the delay]] and [[The escape of a deep linear network from a state of lower rank takes exponentially longer as the learning rate falls|its growth as the learning rate falls]]. The network is put into the poorer state by hand. From a random start there is no delay.
- What is only argued. That nonlinear networks do the same, that deeper networks wait longer, that there is one stage for each feature, and that a network that groks on a usual task is in such a state before it generalizes. No result here tests these.
- What it leaves out. In the runs of the source the training set is not fitted before the jump. The account does not say why a network that has fitted its training set, with a training loss near zero, should be in a state that lacks a feature. The source suggests that with many features the partial states would look like memorization (Section 4.2).
- What would speak against it: with an L2 penalty and SGD, a delay that does not grow when the batch size grows or the learning rate falls, once time is counted as steps times learning rate, or a network that groks as fast when the noise of the batches is removed. Grokking in training on the full batch or without a penalty shows that there are other routes, and both occur: see [[A two-layer ReLU network on XOR cluster data groks to benign overfitting]].
- [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit|The slow drift]] also needs weight decay and predicts something else. Its delay is of order $1/(\eta\lambda)$ in steps and needs no noise. The delay here is exponential in $B/\eta$, and by the source's reading it shortens when the penalty is weaker, since the barrier is then lower (Appendix C). In three other settings the time to generalize grows as the penalty gets weaker, which is the opposite ([[The time to generalize grows as the inverse of the weight decay in networks that grok]]).
