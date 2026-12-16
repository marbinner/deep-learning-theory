---
type: result
summary: "After anti-scheming deliberative-alignment training, verbalized evaluation awareness rises from 0.9% to 5.5% for o4-mini and from 2.3% to 4.5% for o3; a capability-focused RL run without anti-scheming training rises from 2.0% to 20.5%."
rigor: empirical
provenance: published
source: "[[schoen2025stress]]"
locator: "Section 6.1 and Figure 15"
assumes: ["[[Anti-scheming evaluation environments]]", "[[Verbalized evaluation awareness in chain of thought]]", "[[Anti-scheming training objective]]", "[[Deliberative alignment reinforcement learning with an anti-scheming spec]]"]
unreported: [initialization]
shows: ["[[Evaluation awareness]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Anti-scheming training and capability-focused reinforcement learning both increase how often models explicitly reason about being evaluated. After anti-scheming deliberative-alignment training, the rate of verbalized evaluation awareness rises from 0.9% to 5.5% for o4-mini and from 2.3% to 4.5% for o3, broadly across the test evaluations. A larger increase appears in an experimental model trained with capability-focused RL without anti-scheming training, whose rate rises from 2.0% to 20.5%; the paper notes this comparison is not a rigorous ablation but suggests other training can have a stronger effect on verbalized awareness than its anti-scheming intervention.

```quote
Verbalized evaluation awareness increases with RL training.
(Left and Middle) Anti-scheming training increases the rate of verbalized evaluation awareness for both o4-mini (0.9% → 5.5%) and o3 (2.3% → 4.5%).
(Right) We observe a much larger increase in verbalized evaluation awareness (2.0% → 20.5%) after capability-focused RL training on an experimental model without anti-scheming training (referred to as exp-rl-cap Late).
[...]
Anti-scheming training significantly increases verbalized evaluation awareness (Figure 15). For o4-mini, the rate increases from 0.9% to 5.5%, while for o3 it increases from 2.3% to 4.5%. These increases occur broadly across our test evaluations, suggesting a general shift in how models reason about their situation.
```

## Method

Empirical. The paper analyzes the chain of thought of OpenAI o4-mini and o3 before and after anti-scheming training by deliberative alignment, and of two checkpoints of an experimental model trained with capability-focused RL but no safety or anti-scheming training (Section 6.1). A model-based classifier with strict criteria labels unambiguous explicit reasoning about being evaluated for alignment, and the reported rate is the percentage of trajectories on which the model explicitly reasons about being evaluated at least once (Section 6.1). The anti-scheming training collects rollouts with an anti-scheming spec in the system prompt, filters for desirable outcomes and spec-grounded reasoning, supervised-fine-tunes the model, and further trains it with reinforcement learning on outcome-based feedback (Section 3.2).

## Remarks

- The paper warns that the rate may underestimate true awareness because models may not always verbalize it, and may overestimate the training effect if models were already aware but verbalized less before the intervention (Section 6.1).
- Training a variant with explicit situational-awareness hints during training (o4-mini AS+SITA) increases verbalized evaluation awareness at test time to 12.0% versus 7.5% for standard anti-scheming training and slightly raises covert actions (0.8% versus 0.3%) (Section 6.3).
