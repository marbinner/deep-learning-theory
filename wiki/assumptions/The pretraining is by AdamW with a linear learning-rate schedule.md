---
type: assumption
summary: The models are pretrained with the AdamW optimizer, with a linear learning-rate schedule with warmup for the transformers and a decay on validation loss for the LSTMs.
axis: algorithm
source: "[[xie2022explanation]]"
locator: "Appendix F.2 and F.3"
review: draft
---

The models of the GINC experiments are pretrained with the AdamW optimizer. The GPT-2-based transformers (4 and 12 layers) train for 5 epochs with a batch size of 8 and a linear learning-rate schedule with a 1000-step warmup, up to a learning rate of $8\times 10^{-4}$; the 16-layer transformer starts at a constant $8\times 10^{-4}$ and reduces it by a factor of 0.25 whenever the best validation loss does not improve. The LSTM trains for 10 epochs with AdamW starting at a learning rate of $10^{-3}$, reduced by a factor of 0.25 whenever the best validation loss does not go down, with gradient clipping at norm 1.0.

```quote
We train for 5 epochs using the AdamW optimizer (Loshchilov and Hutter, 2019, Kingma and Ba, 2015) with a batch size of 8 and a linear learning rate schedule (with 1000 step warmup) up to a learning rate of 8e-4 for the 4 layer and 12 layer model, while for the 16 layer model we start with a constant learning rate of 8e-4 and reduce by a factor of 0.25 whenever the best validation loss does not improve. [...] The optimizer is AdamW starting with a learning rate of 1e-3, then reducing by a factor of 0.25 whenever the best validation loss does not go down.
```

## Remarks

- The source names the optimizer AdamW and cites both the AdamW and the Adam papers; this note names the condition after the optimizer the source names.
- The source does not name the loss that training reduces; it reports a pretraining loss in its Table 6 without naming it, so the objective part of the setup is left unreported by the empirical result that cites this condition.
- The source does not name the initialization: the transformers are built with the HuggingFace library's default settings other than the number of layers.
