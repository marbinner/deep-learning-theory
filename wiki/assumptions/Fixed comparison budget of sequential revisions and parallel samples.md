---
type: assumption
summary: "Sequential revisions and parallel samples are compared at the same number of candidate generations for a problem."
axis: regime
source: "[[snell2024scaling]]"
locator: "Section 6.1"
review: draft
---

Sequential revisions and parallel samples are compared on an even footing: for a fixed number of candidate generations, the one strategy draws that number of revisions in sequence from the revision model and the other draws that number of attempts at the problem in parallel from the same model. The budgets studied are those swept in the paper, up to 256 generations.

```quote
To test the efficacy of modifying the proposal distribution via revisions, we setup an even comparison between the performance of sampling N revisions in sequence and sampling N attempts at a question in parallel.
```
