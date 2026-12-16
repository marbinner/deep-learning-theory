---
type: assumption
summary: "Incremental classification streams built from Banking77, CLINC150 and TACRED, with 11, 10 and 5 classes per task respectively."
axis: [data, target]
source: "[[kim2026revisiting]]"
locator: "Appendix F.2, Table 19"
review: draft
---

The benchmark streams are built from Banking77 (11 classes per task), CLINC150 (10 classes per task) and TACRED (5 classes per task).

```quote
For each seen task $0,\dots,k$, the buffer takes as many examples as the task has classes from its shuffled training loader (batch size 4), rounded up to whole batches. This gives 8, 12, and 12 examples per task for TACRED (5 classes per task), Banking77 (11), and CLINC150 (10), and 64, 84, and 180 examples in total at the final checkpoint.
```

## Remarks

Banking77 and CLINC150 are intent classification datasets and TACRED is a relation extraction dataset (Section 4.1 of the source). Table 19 reports results for four dataset–method pairs from these three streams on Llama-3.2-1B.
