---
type: result
summary: Continuing a 150M-parameter transformer on the Gauss-Newton quadratic expansion of its loss follows the true validation loss for windows of 9 to 10% of the budget from checkpoints at 80% and 90% of training (Table 1).
rigor: empirical
provenance: published
source: "[[meterez2026defense]]"
locator: "Section 3.3 and Table 1"
assumes: ["[[Next-token prediction on text]]", "[[FineWeb]]", "[[Cross-entropy loss]]", "[[Adam]]"]
unreported: ["initialization"]
models: ["[[Quadratic models of training]]"]
architectures: ["[[Transformers]]"]
review: draft
---

A transformer with 150M non-embedding parameters, 168M with the embedding and unembedding matrices, was trained on 3B tokens from [[FineWeb]] with [[Adam]], the [[Cross-entropy loss|cross-entropy loss]] and a cosine decay of the learning rate to 10% of its peak, at batch sizes 1, 64 and 1024 and sequence length 1024. From checkpoints saved at every 10% of the token budget, training was continued for the next 10% of the budget on the Gauss-Newton quadratic expansion of the loss at the checkpoint, with the optimizer state, the learning-rate schedule and the 4% parameter exponential moving average kept as in the original run. Evaluated on the true validation loss, the quadratic expansion predicted the loss decrease to within 10% of the remaining decrease, the criterion of the source's Table 1, for windows of 9 to 10% of the training budget from checkpoints at 80% and 90% of training, and 1.9 to 10.0% at the checkpoints from 50% to 70% of training; the linearized-network expansion matched better at the earlier checkpoints.

```quote
While early time linearizations quickly diverge from the loss, middle to late time expansions match the ground truth for roughly $5$–$10\%$ of the total training budget. In general, prox matches better than quad at early times as well, across all three batch sizes, and quad only begins to match after $60\%$ of training.
```

## Method

In the source, Section 3.2 and Section 3.3. The model is an OLMO-style transformer with embedding dimension 1024, depth 12 and 16 heads, trained with Adam without weight decay, a warmup of 10%, a small constant $10^{-8}$, $\beta_1=0.9$ and a $\beta_2$ set at step $t$ to $\max(0.95,1-1/(0.01t))$. The optimizer is run on the quadratic expansion for the next 10% of the original token budget, and the resulting exponential moving average of the parameters is evaluated on the true nonlinear model; the table reports the percentage of the budget for which the predicted loss stays within 10% of the remaining loss decrease. The source reports results for batch sizes 1, 64 and 1024, and for cosine decay and for a constant learning rate with an exponential moving average.

## Remarks

- The expansion the source calls `quad` uses the Gauss-Newton matrix of the linearized network rather than the Hessian of the loss, so that the surrogate is convex; the source compares the two spectra in Section 4.2 and leaves the dropped term to future work.
- The source reports that the quadratic expansion is much less accurate at early times, and that the constant-learning-rate run with an exponential moving average is tracked poorly (Section 6; the constant-learning-rate experiment is detailed in Section 3 and Figure 12).
- The source measures the agreement as the fraction of the remaining loss decrease, not as an absolute error, and its checkpoints are every 10% of the token budget, so the statement is about those windows and not about the whole run.
- The source does not report the initialization of the run; the data and the sizes are the ones in the statement.
