---
type: paper
title: "Noise-Driven Escape from Metastable Phases explains Grokking in Deep Neural Networks"
authors: [Ibrahim Talha Ersoy, Karoline Wiesner]
year: 2026
venue: "arXiv preprint"
arxiv: "2606.17120"
summary: Proposes that grokking is an escape driven by SGD noise from a metastable state that L2 regularization creates, and shows such escapes in a three-layer linear network with two modes.
review: draft
---

## What it shows

- The account: with an L2 penalty, a deep network has several stable states that differ in the number of features they have learned. A network in a poorer state stays there until the noise of SGD takes it over a barrier of the regularized loss, and this late jump is what is seen as grokking: [[Grokking is an escape driven by SGD noise from a metastable state that the L2 penalty creates]].
- A linear network with three layers of weights is placed in a state without one of its two modes. It stays there for thousands of epochs and then learns the missing mode abruptly, where a random start takes about ten epochs. With a small training set the test error falls late, to near the training error: [[A deep linear network started without one of its modes learns it abruptly after thousands of epochs of SGD]] (Section 3.1, Figure 1).
- The logarithm of the escape time is linear in the inverse of the learning rate, as for a thermally activated escape: [[The escape of a deep linear network from a state of lower rank takes exponentially longer as the learning rate falls]] (Section 3.3, Figure 2).

## Limits

- All reported measurements are on one small linear network with two modes. No usual grokking task, such as modular addition, is run. For nonlinear networks the paper refers to earlier work that finds phase transitions in the strength of the penalty there too, and argues that the rest carries over (Appendix G).
- The trap is made by hand. The network starts from a checkpoint that was trained with a stronger penalty. From a random start there is no delay.
- The training error does not reach zero, before the escape or after it. The network cannot memorize, so the runs do not show the first phase of grokking as it is seen on algorithmic tasks.
- Only the learning rate is varied, at one batch size. That the ratio of the two sets the escape time is taken from theory.
- The barrier fitted from the escape times is about fifty times the barrier computed along the path of least loss. The paper attributes the gap to the many directions around the path. In its formula (12) this correction is proportional to the temperature, so by that formula it moves the intercept of the fitted line and not its slope.
- The numbers do not all agree with each other. The strength of the penalty in the main experiment is 0.32 in the text and 0.03 in the caption of Figure 1. The regularized loss is written with two different factors of the penalty, in Eqs. (1) and (10), and only the second agrees with the stationarity condition (2). The rest of this point is a recomputation from these formulas with the stated values (strength 0.32, depth three, singular value 0.8), and not a statement of the paper. With Eqs. (2) and (10) the saddle lies near 0.09 and not at 0.41 as reported, and the state without the mode has the lower loss, so it would not be the metastable one. With Eq. (1) it is the metastable one, but the critical strength is then three times the reported one.
- In the experiment with a small training set the stated batch size, 64, is larger than the training set of 25 examples. The paper does not say how batches were drawn there.
