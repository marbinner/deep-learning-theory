---
type: result
summary: "Allocating test-time compute per problem by its difficulty matches or nearly matches best-of-N with up to four times less compute, on MATH with PaLM 2-S*."
rigor: empirical
provenance: published
source: "[[snell2024scaling]]"
locator: "Abstract; Sections 5.3 and 6.2, Figures 4 and 8"
assumes: ["[[Pass-fail problems]]", "[[Test-time compute allocation]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Test-time compute scaling]]"]
review: draft
---

On the 500 test problems of MATH, with a PaLM 2-S* model fine-tuned to revise its answers and to verify steps, choosing the [[test-time compute allocation]] per problem from its difficulty matches or nearly matches the accuracy of a fixed [[best-of-N sampling]] baseline with up to four times less test-time compute. In the search setting the allocation nearly reaches the baseline's accuracy with 16 generations where the baseline uses 64, and in the revisions setting with 64 samples where the baseline uses 256. The paper reports the gain as more than four times for the compute-optimal strategy; in the search setting the curves of the oracle bins and the predicted bins largely overlap in both comparisons against best-of-N (Section 5.3, Figure 4).

```quote
Using this compute-optimal strategy, we can improve the efficiency of test-time compute scaling by more than 4$\times$ compared to a best-of-N baseline.
```

## Method

Difficulty is the model's pass@1 rate on a problem, estimated from 2048 samples and cut into five quantiles; the predicted version replaces the true answer with a verifier's average score on the same samples (Section 3.2). For each difficulty bin and each budget the best-performing strategy on one fold of the test set is chosen and measured on the other fold, and the two folds are averaged, so that the strategy and the measurement do not use the same problems (Section 3.2). In the search setting, beside the standard best-of-N approach the paper sweeps four search strategies with a maximum budget of 256 generations: beam search with the beam width at the square root of the budget, beam search with a fixed beam width of 4, lookahead search with three steps applied to each of the two, and lookahead search with one step applied to the first (Section 5.3). The revisions setting sweeps the ratio of sequential revisions to parallel samples at budgets up to 256 samples (Section 6.2).

## Remarks

- The comparison is against one baseline, best-of-N weighted by the same process reward model, so the gain is a gain over a fixed allocation, not over the best possible allocation.
- The gain is reported with a process reward model trained with Monte Carlo estimates of step correctness, and the paper says a reward model trained on human step labels (PRM800k) was easy to exploit in its setting (Section 5.1).
- The paper reports that beam search at higher budgets falls below best-of-N on the easiest problems, which it attributes to over-optimization against the reward model (Section 5.3).
- The estimate of difficulty costs inference compute of its own, and the reported budgets do not include it (Section 3.2).
