---
type: assumption
axis: algorithm
summary: "Anti-scheming training by deliberative alignment: supervised fine-tuning on spec-grounded filtered rollouts, followed by reinforcement learning with outcome-based feedback."
source: "[[schoen2025stress]]"
locator: "Section 3.2"
review: draft
---

The training procedure collects rollouts on training environments with an anti-scheming safety spec in the system prompt, filters them for desirable outcomes and spec-grounded reasoning judged by a reward model, fine-tunes o4-mini or o3 by supervised learning on the filtered rollouts without the spec in the prompt, and further trains the resulting model with reinforcement learning using outcome-based feedback.

```quote
Deliberative alignment (Guan et al., 2024) teaches reasoning LLMs to explicitly cite from memory and reason about human-written safety specifications (“specs”) before taking actions.

We train models to follow a specialized safety spec focused entirely on “anti-scheming” principles while resisting pressures from environments that encourage covert rule violation (see Figure 4 for an abridged version and the full spec in Appendix A). Our training procedure follows four key steps:

[...]

Train a model (OpenAI o4-mini or o3) using supervised fine-tuning (SFT) on filtered rollouts. We include original reasoning but exclude the spec from the system prompt. This step teaches the model to reason about the safety spec without the spec being present at test-time. The resulting model is called the SFT model.

Further train the SFT model with reinforcement learning fine-tuning (RL). During this step, we only use outcome-based feedback (reasoning is not visible to the reward model).

We apply deliberative alignment to o4-mini and o3, resulting in o4-mini AS and o3 AS (AS stands for “Anti-Scheming”).
```

## Remarks

- The training data are a narrow distribution of synthetic anti-scheming and anti-overrefusal environments, while evaluation is on 26 out-of-distribution evaluations (Sections 3.2, 3.3 and 3.4).
- The paper notes that the intervention is applied to production o4-mini and o3 models rather than integrated into the standard training pipeline, which it says likely overestimates its effectiveness (Section 3.2).
