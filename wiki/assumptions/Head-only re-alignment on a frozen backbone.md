---
type: assumption
summary: "After incremental training, the backbone is frozen and only the output head is re-optimized with cross-entropy on the label tokens."
axis: algorithm
source: "[[kim2026revisiting]]"
locator: "Section 6, Appendix F"
review: draft
---

After an incremental learner has trained the model on a sequence of tasks, the backbone is frozen and only the language-model head is re-optimized, with cross-entropy on the label tokens and no adapters, external encoders or independent classifiers; the backbone receives no gradient updates.

```quote
To test this interpretation, after an IL method has trained the model sequentially, we freeze the backbone and re-optimize only the LM head with a label-token cross-entropy objective, without adding adapters, external encoders, or independent classifiers (Appendix F; full results in Appendix Tables 16–17).
```

## Remarks

The source uses two variants. Task-adaptive JLT adapts the head on the training split of the current task before evaluation and is an oracle-style diagnostic; post-hoc JLT re-aligns the head once per checkpoint with a small replay buffer and restores it after evaluation (Section 6, Appendix F.2).
