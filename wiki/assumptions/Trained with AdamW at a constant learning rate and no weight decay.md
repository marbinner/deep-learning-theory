---
type: assumption
summary: Every model of the experiments is trained by AdamW at a constant learning rate with no warm-up and no weight decay, on batches of fixed size.
axis: algorithm
source: "[[altabaa2026]]"
locator: "Appendix B.1"
review: draft
---

Training uses one optimizer setting for every model: [[AdamW]] at a constant learning rate, with no warm-up, no weight decay, gradient-norm clipping and batches of one fixed size, in mixed precision.

```quote
All models are trained with AdamW, a constant learning rate of $10^{-3}$ with no warmup, no weight decay, gradient-norm clipping at $1.0$, batch size $256$, and bfloat16 mixed precision.
```

## Remarks

- The source states the setting once for all its models, in the appendix of experimental details, and applies it to the from-scratch experiments and to the pretrained language models alike. The learning rate, the batch size and the precision are part of the setting as the source writes it; a result under this condition is about that setting and not about [[AdamW]] in general, which the source's own definition note leaves free in its decay.
- The optimizer is a condition on the `algorithm` and not on the objective: which loss the gradient comes from is a separate part of the setup.