---
type: result
summary: "Repeating the training corpus for up to four epochs costs little: an 8.7-billion-parameter model trained for four epochs finishes 0.5 per cent above the single-epoch model, and downstream performance does not change."
rigor: empirical
provenance: published
source: "[[muennighoff2023scaling]]"
locator: "Section 6 and Figure 4"
assumes: ["[[C4]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Adam with a cosine learning rate schedule]]"]
architectures: ["[[Transformers]]"]
unreported: ["initialization"]
about: ["[[Data-constrained scaling laws]]"]
review: draft
---

For transformer language models trained on [[C4]] with [[Next-token prediction on text|next-token prediction on text]], the [[cross-entropy of the next token]] and [[Adam with a cosine learning rate schedule|Adam with a cosine schedule]], repeating the corpus for a few epochs costs little. Among models trained on the same number of total tokens, those that see less unique data for more epochs have a consistently higher test loss, but the difference for a few epochs is negligible: the 8.7-billion-parameter model trained for four epochs on 44 billion unique tokens finishes training 0.5 per cent above the validation loss of the single-epoch model trained on 178 billion unique tokens. Across the runs of the paper the differences are insignificant up to about four epochs and do not lead to differences in downstream task performance. Repeating further continues to lower the loss, with meaningful gains up to about 16 epochs.

```quote
We find that, while models trained for a single epoch consistently have the best validation loss per compute, differences tend to be insignificant among models trained for up to 4 epochs and do not lead to differences in downstream task performance. [...] For example, the $N=8.7$ billion parameter model trained for four epochs ($D_{C}=44$ billion unique tokens) finishes training with only 0.5% higher validation loss than the single-epoch model ($D_{C}=178$ billion unique tokens).
```

## Method

The comparison holds the number of total tokens fixed: models of the same size are trained on the same number of tokens, and the unique data budget falls from the single-epoch count to smaller fractions of it as the number of epochs rises. The three budgets are $9.3 \times 10^{20}$, $2.1 \times 10^{21}$ and $9.3 \times 10^{21}$ FLOPs, with 2.8, 4.2 and 8.7 billion parameters and 55, 84 and 178 billion training tokens; at each budget the unique data ranges from the full count down to about a fortieth of it, so that the models run from one to 44 epochs (Figure 4). The loss is the cross-entropy on a held-out test set. Downstream performance is measured on 19 natural-language tasks with zero to five in-context examples, 114 scores per model, rescaled to a common range before averaging (Section 7).

## Remarks

- The result is about the return on compute when the data is fixed, not about the optimal allocation: the allocation is [[Excess parameters lose value faster than repeated data]].
- The paper reports that a few epochs are benign in its own runs on C4 and on OSCAR, and that the training loss falls far below the test loss as the number of epochs rises, so that the test loss is the quantity that must be read (Appendices H and I).
- A small spike in the validation loss at the start of a new epoch is temporary in these runs; the paper reports that the loss continues to fall after it (Appendix J).
