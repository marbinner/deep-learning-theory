---
type: assumption
summary: The training loss is computed only on the final answer at the last loop, and intermediate recurrent states or intermediate-loop predictions receive no loss.
axis: objective
source: "[[xue2026beyond]]"
locator: "Section 1"
review: draft
---

**Outcome-only supervision** means that the training loss is computed only on the final answer produced at the last loop; no intermediate recurrent state and no intermediate-loop prediction is given a target or enters the loss. The model is free to choose whatever intermediate computation it uses to reach that final answer.

```quote
This question is particularly important under outcome-only supervision (Lightman et al., 2023; Jia et al., 2025)—for example, in RL the reward is often assigned solely based on the final answer, and looped Transformers similarly provide no explicit guidance about how intermediate computation should proceed.
```

## Remarks

- The active ingredient is what is left unsupervised: the loop trajectory. The loss may be cross-entropy on a discrete answer or squared error on a continuous one; the condition fixes which outputs are supervised, not the loss function.
- This is the condition under which [[liang2026beyond]], [[xue2026beyond]], [[zhang2026recurrence]], [[sesodia2026inside]] and the final-only arm of [[wu2026shared]] train their looped models. It is not the same as [[Loss on the answer tokens]], which fixes which tokens of a sequence are scored but not whether hidden loop states are supervised.
