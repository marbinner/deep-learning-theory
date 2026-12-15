---
type: definition
kind: object
summary: "A task that recovers an unknown low-rank matrix from a subset of its entries, with reconstruction error measured as the average squared error per entry of the whole matrix."
axis: [data, target]
source: "[[kleinman2024critical]]"
locator: "Section 4 and Eq. (9)"
review: draft
---

A **low-rank matrix completion task** is a task in which an unknown ground-truth matrix of low rank is recovered from a subset of its entries: a matrix is fitted to the observed entries by minimizing the squared error on them, generalization is to the entries that were not observed, and the source measures reconstruction error as the average squared error per entry of the whole matrix. The source fits the matrix through a [[Deep linear network (definition)|deep linear network]] parameterization, a product of $L$ square weight matrices, and in its experiments the ground-truth matrices have size $100 \times 100$.

```quote
Matrix completion is a general problem of imputing missing values in a matrix, given some number of observed entries of the ground-truth matrix. [...] Typically the ground-truth matrix $M$ is assumed to be low rank to make the problem tractable.
```

## Remarks

- The source writes the observed entries as `\Omega`, the ground-truth matrix as `M` and the fitted matrix as `W`; this note describes the task without those symbols because $\Omega$ is reserved for orders of growth.
- The source uses the squared error of Eq. (9) of [[kleinman2024critical]], averaged over the observed entries in its experiments, and it sets losses during pre-training and the final task on the same observations unless stated otherwise (Section 4.1 and Appendix A.2).
