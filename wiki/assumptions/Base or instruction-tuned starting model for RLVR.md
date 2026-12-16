---
type: assumption
summary: "RLVR starts from pretrained base models on mathematics tasks and from instruction-tuned models on coding and visual-reasoning tasks."
axis: initialization
source: "[[yue2025does]]"
locator: "Section 2.1"
review: draft
---

RLVR training is applied directly to a pretrained base model without supervised fine-tuning for mathematics tasks, using the base model as the starting model. For coding and visual-reasoning tasks, training starts from an instruction-tuned model, and the paper compares the finetuned model with its RLVR-trained counterpart.

```quote
Zero RL Training applies RL directly to the base model without any supervised fine-tuning (SFT) Guo et al. (2025). To clearly study the effect of RLVR, we follow this zero-RL setting for all math tasks using pretrained models as start model. However, for coding and visual reasoning tasks, open-source work typically uses instruction-tuned models as starting points, primarily due to the training instability and limited effectiveness of using a pure zero-RL setting. Following this convention, we compare the finetuned model with its RLVR-trained counterpart to focus solely on the effect of RLVR.
```

## Remarks

- The math experiments use zero-RL SimpleRLZoo models trained from Qwen2.5-7B, 14B, 32B and LLaMA-3.1-8B, and the paper names its code and visual-reasoning starting checkpoints in Sections 3.2 and 3.3 ([[yue2025does]]).
