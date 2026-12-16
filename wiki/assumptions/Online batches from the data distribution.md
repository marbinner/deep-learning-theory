---
type: assumption
summary: At every update step a fresh batch is drawn independently from the data distribution, rather than from a fixed finite training set.
axis: algorithm
source: "[[corlouer2026stochastic]]"
locator: "Section 2.4, online learning"
uses: ["[[Stochastic gradient descent (definition)]]"]
review: draft
---

Each update of [[Stochastic gradient descent (definition)|stochastic gradient descent]] uses a batch drawn directly from the joint distribution of inputs and labels, independently of the earlier batches, rather than a subsample of a fixed finite dataset. Equivalently, the training task is in the online (infinite-sample) limit. The source's Section 2.4 says that Appendix A discusses the relaxation to the offline case, but the appendix that treats the offline, finite-dataset case is Appendix G (headed `Offline, finite-dataset case`); Appendix A is the setup.

```quote
Online learning: Batches are sampled directly from the data distribution, rather than from a finite dataset. This can be seen as a large-sample limit of the offline, finite-dataset case; Appendix A discusses relaxation to the offline case.
```

## Remarks

- The condition fixes how the stochastic gradient noise is generated; the batch size and learning rate are parameters of the algorithm note.
- In the experiments of [[corlouer2026stochastic]], online learning is the default unless otherwise specified (Appendix H.1), and the source states that its theoretical results are about this case (Appendix H.3).
