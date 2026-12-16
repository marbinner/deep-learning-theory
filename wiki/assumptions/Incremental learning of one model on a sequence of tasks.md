---
type: assumption
summary: "A learner receives a sequence of tasks and updates the same model sequentially from the first task to the last."
axis: algorithm
source: "[[kim2026revisiting]]"
locator: "Section 2.1"
review: draft
---

The learner receives a sequence of tasks and updates the same model sequentially from the first task to the last.

```quote
We consider an incremental learner that receives a sequence of tasks $D=\{D_{1},D_{2},\cdots,D_{T}\}$, where each task $D_{t}=\{(x_{t}^{i},y_{t}^{i})\}_{i=1}^{N_{t}}$ contains inputs $x_{t}^{i}\in X_{t}$ and labels $y_{t}^{i}\in Y_{t}$. The learner updates the same model sequentially from task 1 to task $T$.
```

## Remarks

The specific incremental learning methods evaluated on the language backbones are Base, ER, DER++, CLSER, L2KD, LAMOL variants and PCLL, described in Section 4.1 and Appendix C of the source.
