---
type: result
summary: Increasing the batch size speeds training up almost linearly below the gradient noise scale and stops helping above it, and the measured noise scale predicts that critical batch size across tasks.
rigor: empirical
provenance: published
source: "[[mccandlish2018empirical]]"
locator: "Section 2.2, Section 2.3 and Section 3"
quantity: ["[[Gradient noise scale]]"]
assumes: ["[[The batch is much smaller than the training set]]", "[[Stochastic gradient descent (definition)]]", "[[Stochastic gradient descent with momentum]]", "[[Adam]]", "[[Atari agents are trained with A2C and RMSProp]]", "[[Dota agents are trained with asynchronous PPO]]"]
architectures: ["[[Convolutional networks]]", "[[Recurrent networks]]"]
unreported: [initialization, objective]
review: draft
---

When the batch size is much smaller than the [[Gradient noise scale|gradient noise scale]], increasing it increases the progress made in the loss almost linearly; when it is much larger, increasing it has almost no effect, and the switch between the two regimes is at $B \approx \mathcal{B}_{\mathrm{noise}}$. Across the tasks the source measures — MNIST, SVHN, CIFAR-10, ImageNet, a [[One Billion Word Benchmark|Billion Word]] LSTM, seven Atari games, Dota and an SVHN autoencoder — the measured noise scale predicts the critical batch size, the batch size beyond which more data stops buying progress, at the order of magnitude level, even as that size ranges from 20 for an SVHN autoencoder to over ten million.

```quote
Equation 2.7 implies that when the batch size is much smaller than the noise scale, $B\ll\mathcal{B}_{{\rm noise}}$, the second term in the denominator dominates the first, so increasing the batch size $B$ linearly increases the progress in loss. This is the small batch regime, where increases in batch size linearly speed up training. By contrast, when $B\gg\mathcal{B}_{{\rm noise}}$, then the first term dominates, so that increasing $B$ has almost no effect on the progress in loss. This is the large batch regime where increases in batch size do not speed up training and simply waste computation; the switch between the two occurs at $B\approx\mathcal{B}_{{\rm noise}}$ (see Figure 3). [...] We find that the gradient noise scale predicts the critical batch size at the order of magnitude level, even as the latter varies from 20 (for an SVHN autoencoder) to over 10 million (consistent with prior results reported in [BCD+18]).
```

## Method

The critical batch size is defined by fitting the tradeoff between the number of optimization steps and the number of examples processed to the hyperbolic relation of Equation 2.11, and taking the ratio of the fitted minimum number of examples to the fitted minimum number of steps (Equation 2.12). For each task the source tunes the learning rate separately at each batch size by a grid search (Appendix A.2), fits the Pareto fronts in log space (Appendix A.3), and compares the result with the noise scale measured during a single well-tuned run (Appendix A.1). The tasks and optimizers are: MNIST with SGD, SVHN with SGD and Adam, CIFAR-10 and ImageNet with momentum, a Billion Word LSTM with Adam, Atari with RMSProp, and Dota with PPO (Appendix A.4).

## Remarks

- The first half of the statement is a consequence of the local quadratic model of Section 2.2, which the paper calls a derivation under unfounded assumptions; the second half is the measurement. The source lists the assumptions and caveats in Section 2.4: the picture is local and short-sighted, the Hessian may be poorly conditioned, the simplified noise scale ignores that, the learning rate is assumed tuned, and the expansion is only to second order.
- The measured ratio of the simplified noise scale to the critical batch size varies by about an order of magnitude between tasks, and the paper lacks an explanation for the variation (Section 5).
- Both the noise scale and the critical batch size typically grow by an order of magnitude or more during a run, so the critical batch size depends on the level of performance to which the model is trained (Sections 2.3 and 3.1).
