---
type: result
summary: On transformer language models trained on FineWeb, the gap between Adam and well-tuned SGD is large at common batch sizes and shrinks as the batch size falls, while Adam's own performance is barely affected.
rigor: empirical
provenance: published
source: "[[sreckovic2025batch]]"
locator: "Section 2.3, Figure 20, Section 2.4, and the abstract"
assumes: ["[[FineWeb]]", "[[Stochastic gradient descent with momentum]]", "[[Adam]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Why adaptive methods beat SGD on transformers]]"]
review: draft
---

On [[Transformers|transformer]] language models trained on [[FineWeb]] at a fixed token budget, with the learning rate of each method tuned and momentum used, [[Stochastic gradient descent with momentum|SGD with momentum]] is much less efficient than [[Adam]] at the batch sizes commonly used, and its loss improves as the batch size falls, so that the gap between the two methods shrinks drastically at small batch sizes. Adam's performance changes only marginally when the batch size is reduced. The paper reports the same trend on SlimPajama, and small-batch SGD is competitive with Adam up to 1B parameters (Section 2.4).

```quote
at a fixed token budget, SGD is inefficient compared to Adam when common batch size values are used; however, while Adam’s performance is only marginally affected when reducing the batch size, well-tuned SGD quickly catches up in this regime, drastically shrinking the gap.
```

## Method

The model is a 160M-parameter decoder-only transformer with RMSNorm layers, rotary position embeddings and a gated feed-forward block, trained on FineWeb (Section 2.1). The sweep over batch sizes at a fixed token budget is the experiment of Section 2.3 repeated on FineWeb (Figure 20, left), with batch sizes from 8 to 1024; the earlier fixed-budget experiment of Section 2.2 on SlimPajama uses batch sizes 1, 16 and 1024 (Table 1). Both are at a fixed token budget rather than a fixed number of steps (Section 2.2, Section 2.3, Appendix A.3). SGD uses momentum 0.98 and Adam the decay rates 0.95 and 0.95, with the learning rate tuned separately for each optimizer and batch size (Section 2.3). The statement is about the runs on FineWeb; the paper also reports the same trend on SlimPajama, and at 410M and 1B parameters for small batches (Section 2.4).

## Remarks

- The source's finding is about the ranking of optimizers at a fixed token budget, not about the number of steps: at a fixed number of steps, large-batch SGD keeps improving with more steps, while the paper's claim that SGD can match Adam is made for a sufficiently small batch size (Section 2.3, Figure 4).
- The statement does not say that small batches are practical at scale; the paper says its aim is to probe the theory, not to recommend settings (Section 6).
- The paper reports that SignSGD with momentum behaves like Adam across batch sizes, and attributes the difference to the batch-dependent mean update of signed methods (Section 5); that mechanism is a claim of the source's theory, not this observation.
- The statement is about the gap and not about the distribution of the gradient noise; the source states that the accounts in terms of noise that it reviews do not explain why increasing stochasticity shrinks the gap (Section 3).