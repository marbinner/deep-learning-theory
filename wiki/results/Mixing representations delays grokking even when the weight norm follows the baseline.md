---
type: result
summary: Mixing the representations of a batch during training delays grokking in a one-layer transformer, also when the weights are rescaled so that their norm follows the undisturbed runs.
rigor: empirical
provenance: published
source: "[[khanh2026entropy]]"
locator: "Section 6, Table 1 and Figure 4; Appendix C; limits in Section 13"
assumes: ["[[Modular addition task]]", "[[AdamW]]", "[[Weight decay (definition)]]", "[[Cross-entropy loss]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
shows: ["[[Grokking]]"]
about: ["[[Grokking]]"]
supports: ["[[On algorithmic tasks test accuracy waits for a structured representation that fitting the training set does not need]]"]
review: draft
---

A one-layer transformer learns the [[Modular addition task|modular addition task]] modulo 97 from 20% of the pairs, with [[AdamW]], [[Weight decay (definition)|weight decay]] 1 and the [[Cross-entropy loss|cross-entropy loss]]. Undisturbed, 10 of 10 seeds generalize, after 14,360 steps on average. At every step of the disturbed runs, the representation of each example before the readout is mixed with that of the next example in the batch, which gets a weight of $0.1$. All 10 seeds then generalize, after 19,420 steps on average (p-value of the difference $0.044$). When the weights are also rescaled so that their norm follows that of the undisturbed runs, 28 of 30 seeds generalize within 50,000 steps, after 22,664 steps on average (p-value $5\times10^{-5}$).

```quote
An extended norm-control experiment ($n=28/30$ seeds grokked) — in which weight norms are rescaled to exactly match the baseline norm trajectory while mixing remains active — produces a substantially larger delay ($+8{,}304$ steps, $p=5\times 10^{-5}$, Cohen’s $d=1.55$). Since norm is held constant yet grokking is strongly delayed, these results provide interventional evidence that entropy collapse, not parameter norm growth, is the primary driver of delayed generalisation in our setting
```

## Method

The transformer has width 128, 4 attention heads and a feedforward layer of 512 units. It is trained with learning rate $10^{-3}$, momentum parameters $0.9$ and $0.98$ and batches of 512, for at most 50,000 steps, and evaluated every 200 steps. The grokking time is the first evaluation with test accuracy at least $0.99$. The mixing replaces the representation of each example before the readout by $0.9$ times itself plus $0.1$ times that of the next example, cyclically over the batch. The loss is the average of the losses with and without mixing (Appendix C). The p-values are from one-sided Mann-Whitney U tests against the 10 undisturbed seeds (Section 4). The source does not say how the two seeds that did not generalize within the budget enter the average, and it gives the added delay of the first comparison as 5,020 steps although its two averages differ by 5,060.

## Remarks

- The support is for the part that the state of the representation, and not the norm, sets the time. The source measures the spectral entropy of the representations, which stays high longer under mixing, and not the structure that solves the task. In the same paper the entropy of an MLP collapses without generalization, so a low entropy is not yet the right structure.
- The source has not ruled out side effects of the mixing: altered gradients, other second moments in AdamW, or an interaction with the attention softmax. It calls them plausible confounders (Section 13).
- The runs with matched norm are delayed more than those with mixing alone. The source does not say whether the norm is matched as a whole or layer by layer, and gives no run with rescaling but without mixing.
- In the undisturbed runs the norm grows and then stays level (Figure 1), which bears on [[Grokking comes from a weight norm that starts too high and has to fall to a critical value|the account by a critical norm]]; that observation belongs to [[Spectral entropy collapse precedes grokking and predicts remaining time with a fitted power law]].
- The times are thresholds on accuracy, counted from the start. The source gives no memorisation times for the disturbed runs, so it does not show how much of the added time falls on the fit of the training set.
