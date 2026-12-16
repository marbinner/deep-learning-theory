---
type: definition
kind: procedure
summary: "A prolonged reinforcement-learning recipe for reasoning language models: GRPO with decoupled clipping, KL control, reference-policy resets and diverse verifiable tasks."
axis: algorithm
source: "[[liu2025prolonged]]"
locator: "Sections 1, 2.3 and 2.3.1"
review: draft
---

**Prolonged reinforcement learning** (ProRL) is the recipe of [[liu2025prolonged]] for training a reasoning language model by reinforcement learning over many steps. It uses Group Relative Policy Optimization with decoupled lower and upper clipping and dynamic sampling of prompts that are neither always solved nor always failed (DAPO), adds a KL penalty between the current policy and a reference policy, periodically resets the reference policy to a recent policy snapshot and reinitializes the optimizer state, and trains on a diverse set of verifiable tasks — mathematics, code, STEM, logic puzzles and instruction following — for more than 2k steps (Sections 1, 2.3 and 2.3.1).

```quote
We introduce ProRL, a novel training methodology that incorporates KL divergence control, reference policy resetting, and a diverse suite of tasks. [...] First, we introduce ProRL, a recipe designed to enable extended RL training periods that facilitate deeper exploration of reasoning strategies. It enables more than 2k training steps and scale the training data across diverse tasks—from traditional math and code tasks to STEM problems, logical puzzles, and instruction following, which we hypothesize, are crucial for generalization.
```

## Remarks

- The source describes starting from the well-initialized reasoning checkpoint DeepSeek-R1-Distill-Qwen-1.5B, already capable of generating coherent chains of thought, rather than from a base model prior to any supervised fine-tuning (Section 2.3.1); this definition fixes the training recipe and does not fix the starting checkpoint.
- The source's KL penalty has a coefficient it writes with the Greek letter beta, and the reference-policy reset replaces the reference with a recent snapshot and reinitializes the optimizer state (Section 2.3.1). This note declares no new symbol because it describes the recipe in words.
