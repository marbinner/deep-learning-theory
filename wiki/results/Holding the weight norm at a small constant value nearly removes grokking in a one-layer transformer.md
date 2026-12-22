---
type: result
summary: A one-layer transformer on modular addition that starts at 0.8 times the standard scale and keeps that weight norm learns the training and the test set almost together.
rigor: empirical
provenance: published
source: "[[liu2022omnigrok]]"
locator: "Section 5.1 and Figure 7; Section 2 for the constraint"
assumes: ["[[Modular addition task]]", "[[AdamW]]", "[[Weight decay (definition)]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
unreported: [objective]
shows: ["[[Grokking]]"]
about: ["[[Grokking]]"]
supports: ["[[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]"]
review: draft
---

A one-layer transformer learns the [[Modular addition task|modular addition task]] modulo 113 with [[AdamW]] and [[Weight decay (definition)|weight decay]] 1. Trained from its normal initialization it groks. Its weight norm first grows, is highest while the network overfits, and is below its initial value when the network generalizes. When the weights start at $0.8$ times the standard scale and the norm is held at that value during the whole training, training and test accuracy improve together, and grokking is almost eliminated.

```quote
Weight norm first increases, and is highest during the period of overfitting, but then drops to become lower than initial weight norm when the model generalizes. (b) Constrained optimization at constant weight norm $(\alpha=0.8)$ largely eliminates grokking, with test and train accuracy improving concurrently. [...] reducing the initialization scale and constraining optimization to hold model weight norm constant over training brings train accuracy and test accuracy learning curves together, almost eliminating grokking.
```

## Method

The transformer has width 128, 4 attention heads and an MLP layer of 512 ReLU units, and is trained with learning rate $10^{-3}$, following the setup of [[nanda2023progress]]. The norm is the Euclidean norm of all weights. Section 2 describes how the source trains at a fixed norm: after each unconstrained step the weights are rescaled back to their original norm. The source shows the accuracy curves of training without and with the constraint (Figure 7) and compares them by eye. The text gives neither the loss, nor the share of the pairs used for training, nor the number of seeds, and it does not say whether weight decay stays on under the constraint.

## Remarks

- The delay is read from accuracy curves. The test loss of these runs is not described.
- Two things change at once: the smaller start and the constraint. The source does not run either alone, so the result does not say which of them removes the delay. In an MLP, a small start without the constraint does not shorten the delay: [[A one-shot change of the weight norm leaves the grokking time of an MLP nearly unchanged]].
- The result does not tell the norm account from its neighbours. A smaller scale also makes the network less lazy, which [[Grokking arises when a network first fits in the lazy regime and leaves it late|the lazy account]] says shortens the delay. If memorising needs more norm than generalizing, as [[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one|the account by circuit efficiency]] says, a small fixed norm leaves less room for memorising. No kernel and no circuit was measured.
- The norm is held below the value that training from the normal start reaches while it overfits. The opposite intervention, holding the norm high, is in [[Clamping the weight norm after memorisation makes grokking delay exponential in the held norm]].
