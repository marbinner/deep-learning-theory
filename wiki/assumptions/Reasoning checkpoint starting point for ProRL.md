---
type: assumption
summary: "ProRL starts from DeepSeek-R1-Distill-Qwen-1.5B, a checkpoint already capable of generating coherent chains of thought."
axis: initialization
source: "[[liu2025prolonged]]"
locator: "Section 2.3.1"
review: draft
---

ProRL training starts from the well-initialized checkpoint DeepSeek-R1-Distill-Qwen-1.5B, already capable of generating coherent chains of thought, rather than from a base model before supervised fine-tuning.

```quote
Recent works [4, 7, 5, 18] have argued for the removal of the KL penalty, citing that models naturally diverge during training on chain-of-thought reasoning tasks. We observe that this perspective often applies to base models prior to any supervised fine-tuning. In contrast, we begin from a well-initialized checkpoint (DeepSeek-R1-Distill-Qwen-1.5B) already capable of generating coherent CoT outputs. In this context, retaining a KL penalty is still beneficial for both stability and sustained entropy.
```

## Remarks

- The source calls DeepSeek-R1-Distill-Qwen-1.5B a well-initialized checkpoint already capable of generating coherent chains of thought; it does not use the label "supervised-finetuned" for this checkpoint in this passage ([[liu2025prolonged]], Section 2.3.1).
