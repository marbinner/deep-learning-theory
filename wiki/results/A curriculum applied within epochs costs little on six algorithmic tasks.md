---
type: result
summary: On six algorithmic tasks with small transformers, a difficulty sort applied within each epoch, when every epoch is a full pass over the data, costs at most 1.9 times the shuffled transition time with the main difficulty keys.
rigor: empirical
provenance: published
source: "[[kotte2026order]]"
locator: "Sections 5.2 and 5.8"
about: ["[[Grokking]]", "[[Curriculum learning]]"]
assumes: ["[[Algorithmic reasoning tasks]]", "[[AdamW]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
review: draft
---

On the six algorithmic tasks of [[A difficulty sort blocks grokking at fixed exposure]], each epoch is one full pass over the training data in one fixed sorted order (the same sort in every epoch), against a control that draws a fresh permutation each epoch; exposure is equal at every epoch boundary and only the within-epoch order varies. On the three tasks with a two-layer transformer the epoch-sorted runs stay within $0.87\times$ to $1.3\times$ of the shuffled ones, and sorting 8 elements is unchanged. A residual remains on the greatest common divisor ($1.3\times$) and on 4-digit addition (up to $1.9\times$), whose 156-step epochs are longer than the sorted stretches that already delay modular addition modulo 97. The exception is the greatest common divisor sorted by its label, where one class fills about 60% of every epoch and even the epoch sort costs at least $128\times$ (Section 5.8 of the source).

```quote
When every epoch is one full pass over the data, sorting within it costs little. Table 2 varies only the order within each epoch, on all six tasks, and the orders-of-magnitude effect disappears. On the three Group A tasks epoch-sorted runs stay within 0.87–1.3$\times$ of shuffled ones, and sort-8 is unchanged. A residual remains on GCD (1.3$\times$) and on 4-digit addition (up to 1.9$\times$), whose 156-step epochs are longer than the sorted stretches that already delay mod-97 addition (§5.3). [...] in 18 of 26 cells with a structured key and in all 12 with the permuted key. The largest exception is GCD sorted by its label, where one class fills about 60% of every epoch and even the epoch sort costs $\geq$128$\times$.
```

## Method

As in [[A difficulty sort blocks grokking at fixed exposure]]: the same tasks, models, AdamW settings and budgets, five seeds per cell, evaluation every 25 steps, transition time the first evaluation step at which validation accuracy reaches $0.9$. The epoch sort repeats one fixed sorted permutation of the training set in every epoch, with ties broken once per run; the control draws a fresh permutation per epoch. The robustness section of the source repeats both sorts with one to three alternative structured difficulty keys per task and with a key that permutes the difficulty values, and repeats the main tables at accuracy thresholds $0.5$, $0.7$ and $0.99$.

## Remarks

- What separates the global sort from the epoch sort is not the order within any stretch, which is sorted in both, but whether each stretch covers the whole difficulty range (Section 5.2 of the source).
- The claim is bounded by the difficulty keys and the default weight decay: with the permuted key the epoch sort stays within $1.5\times$ of shuffled in all 12 cells, and on the greatest common divisor sorted by its label it fails.
- The epoch length alone does not explain the residual: sorting 8 elements has the same 156-step epochs and shows no residual.
