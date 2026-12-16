---
type: assumption
axis: algorithm
summary: "The model is trained by the Adam optimizer at a fixed learning rate with no weight decay, over batches of a fixed size and a stated number of tokens."
source: "[[piotrowski2025constrained]]"
locator: "Appendix B"
uses: ["[[Adam]]"]
review: draft
---

The parameters are found by the [[Adam]] optimizer with a fixed learning rate of $10^{-4}$ and no weight decay, on batches of $128$ sequences, each model trained for approximately $15$ million tokens. The source states one learning rate for every model of its sweep over the hidden Markov parameters; the schedule is constant, as [[Constant learning rate]] defines. The condition names the optimizer with its step size and stopping time, and says nothing about the loss it reduces.

```quote
Models are trained on next-token prediction using cross-entropy loss, with batch size 128. We use Adam optimizer (Kingma & Ba, 2017) with a $10^{-4}$ learning rate and no weight decay. Each model is trained for approximately 15 million tokens.
```

## Remarks

- The optimizer is [[Adam]] with its two decay rates at their defaults; the source names no schedule, and a fixed learning rate is the constant one, [[Constant learning rate]].
- The condition is one of the settings of [[The first attention layer of a transformer trained on Mess3 data runs a constrained belief update in the belief simplex]], whose analysis reads the weights a run of this training produces.
- The source's single-layer models are trained with this optimizer (Appendix B); for its 4-layer models it says only that they were trained on the same Mess3 data (Section 4.5), and names no optimizer for them.