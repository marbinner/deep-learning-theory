---
type: result
summary: In a teacher-student MLP, a one-layer transformer on modular addition and an MLP on MNIST, the steps to a fixed test accuracy grow in proportion to the inverse of the weight decay.
rigor: empirical
provenance: published
source: "[[liu2022omnigrok]]"
locator: "Section 3 and Figure 2(c); Appendix C and Figure 10"
assumes: ["[[Weight decay (definition)]]"]
models: ["[[Teacher-student setup]]", "[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
shows: ["[[Grokking]]"]
about: ["[[Grokking]]"]
supports: ["[[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]", "[[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]]", "[[Grokking arises when a network first fits in the lazy regime and leaves it late]]"]
review: draft
---

In three settings in which networks with a small weight decay fit the training set long before they generalize, the number of steps to a fixed test accuracy grows in proportion to the inverse of the [[Weight decay (definition)|weight decay]] $\lambda$:

- a tanh MLP that learns from 100 examples labelled by a teacher network of the same shape, started at twice the standard scale, for $\lambda$ between $0.03$ and $1$. The number of steps to 95% training accuracy does not depend on $\lambda$;
- a one-layer transformer on the [[Modular addition task|modular addition task]] modulo 113, over about two orders of magnitude of $\lambda$, for each random seed separately;
- a ReLU MLP on 1,000 images of [[MNIST]], started at nine times the standard scale, for $\lambda$ between about $0.1$ and $1$.

```quote
the time (number of steps) to reach 95% training accuracy is independent of weight decay $\gamma$, while the time to reach 95% test accuracy is inversely proportional to the weight decay [...] we find that $t\propto\gamma^{-1}$ holds across roughly two orders of magnitude of $t$ and $\gamma$. There is some seed dependence on the generalization time (some seeds consistently require longer to generalize), but for each seed (corresponding to a particular model initialization) the relation $t\propto\gamma^{-1}$ appears to fit the data well. [...] we find that for $\gamma$ roughly between 0.1 and 1.0 the relation $t\propto\gamma^{-1}$ holds.
```

## Method

- Teacher-student (Section 3): teacher and student are tanh MLPs with layers of 5, 100, 100 and 5 units, initialized with different seeds by the default of PyTorch, and the weights of the student are multiplied by 2. There are 100 training and 100 test inputs from a standard Gaussian. The student is trained with [[Adam]], learning rate $3\times10^{-4}$, for $10^5$ steps. The task is regression. An example counts as correct when its prediction error is below $0.01$, and the time is the step at which accuracy reaches 95%.
- Transformer (Appendix C): width 128, 4 attention heads, an MLP layer of 512 ReLU units, 30% of all pairs for training, [[AdamW]] with learning rate $10^{-3}$, following the setup of [[nanda2023progress]].
- MNIST (Appendices A and C): a ReLU MLP of depth 3 and width 200, with initial weights multiplied by 9, trained on 1,000 images with the squared error, AdamW with learning rate $10^{-3}$ and batches of 200.
- In Appendix C the source sweeps a grid of weight decays and records the number of steps until the test accuracy reaches a specified level. It does not name the level in the text.

## Remarks

- The delay is measured in accuracy in all three settings, not in the test loss.
- The law does not tell the accounts that it supports from each other. A norm that shrinks at a rate set by the weight decay gives it, and [[kumar2023grokking]] (Section 13) argues that the passage from lazy to feature learning gives the same dependence.
- The support for [[Grokking arises when a network first fits in the lazy regime and leaves it late|the lazy account]] is weak. That account does not need weight decay, and the law follows only for the version in which weight decay ends the lazy phase. The source measures no kernel. For a one-layer transformer on modular addition, [[kumar2023grokking]] (Appendix 14) reports that weight decay makes the loss deviate from its linearization quickly, although the network groks. So only the two settings with an enlarged start speak for it.
- The teacher-student part is weak evidence about delayed generalization. [[kumar2023grokking]] (Section 16.3) finds on the same task that the delay is in the accuracy and comes from the choice of the threshold, while the training loss tracks the test loss: [[The student-teacher delay of Omnigrok is in the thresholded accuracy and not in the loss]]. The other two settings are classification tasks.
- The transformer has no enlarged initialization: the source reports none for this sweep. The law is therefore not tied to an enlarged start.
- On MNIST the law fails at both ends. Very large weight decay seems to disturb the optimization, and with very small weight decay the network generalizes sooner than the law says, which the source tentatively puts down to implicit regularization.
- The source does not name the loss of the teacher-student runs or of the transformer.
