---
type: definition
kind: procedure
aliases: [Task arithmetic]
summary: "Editing a model's weights by element-wise operations on task vectors: negating them to forget, adding them to combine tasks."
source: "[[ilharco2023editing]]"
locator: "Section 2"
about: ["[[Task arithmetic and model merging]]"]
uses: ["[[Task vector]]"]
review: draft
---

**Task arithmetic** is the family of operations that apply a task vector $\tau$ to model weights $\theta$ by element-wise arithmetic, giving the new weights $\theta_{\mathrm{new}} = \theta + s \tau$ with the scaling $s$ of [[Task vector]]:

- **negation**, $\tau_{\mathrm{new}} = -\tau$, which makes the model worse on the task the vector came from;
- **addition**, $\tau_{\mathrm{new}} = \sum_i \tau_i$ over several tasks, which builds a multi-task model;
- **analogy**, $\tau_{\mathrm{new}} = \tau_{\mathrm{C}} + (\tau_{\mathrm{B}} - \tau_{\mathrm{A}})$, where the four task vectors belong to tasks that form an analogy: the task vector of task C plus the difference of the task vectors of tasks B and A improves the model on a fourth task, even with little or no data for it.

> [!notation]
> - $\tau_{\mathrm{new}}$ — the task vector that task arithmetic applies to the weights.

```quote
We focus on three arithmetic expressions over task vectors [...] negating a task vector, adding task vectors together, and combining task vectors to form analogies. All operations are applied element-wise to the weight vectors. [...] When negating a task vector $\tau$, applying the resulting vector $\tau_{\textrm{new}}=-\tau$ corresponds to extrapolating between the fine-tuned model and the pre-trained model. [...] Adding two or more task vectors $\tau_{i}$ yields $\tau_{\textrm{new}}=\sum_{i}\tau_{i}$, and results in a multi-task model proficient in all tasks [...] the task vector $\tau_{\textrm{new}}=\tau_{C}+(\tau_{B}-\tau_{A})$ improves performance on task $D$, even if there is little or no data for that task.
```

## Remarks

- The source determines the scaling term on held-out validation sets; the merged models of [[yadav2024ties]] and the theory of [[zhou2025vectors]] take it as a fixed coefficient (written `$\alpha$` there).
- Averaging fine-tuned models of one task rather than task vectors is a related but distinct procedure, [[Model soup (definition)]].