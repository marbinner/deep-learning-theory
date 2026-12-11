---
type: result
summary: MEMIT inserts 10,000 associations into GPT-J and GPT-NeoX in one batch, with an editing score of 85.8 and 82.0 on CounterFact, against 50.3 for sequential ROME and 67.6 for fine-tuning with weight decay.
rigor: empirical
provenance: published
source: "[[meng2023mass]]"
locator: "Section 5.2.2 and Table 2"
assumes: ["[[CounterFact]]", "[[MEMIT]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
quantity: ["[[Editing score]]"]
review: draft
---

On GPT-J (6B) and GPT-NeoX (20B), [[MEMIT]] inserts 10,000 associations in one batch. On 10,000 CounterFact facts, MEMIT reaches an [[editing score]] of 85.8 in GPT-J, with efficacy 98.9%, paraphrase success 88.6% and neighbourhood success 73.7%; in GPT-NeoX it reaches 82.0, with 97.2%, 82.2% and 70.8%. In GPT-J, sequential ROME scores 50.3, fine-tuning with weight decay 67.6 and MEND 23.1. The paper reports that, in GPT-J, MEMIT's score is higher than every baseline at 10,000 edits, and that fine-tuning with weight decay does well on the probability-based metrics but suffers generation failure.

```quote
We develop MEMIT, a method for directly updating a language model with many memories, demonstrating experimentally that it can scale up to thousands of associations for GPT-J (6B) and GPT-NeoX (20B), exceeding prior work by orders of magnitude.
```

## Method

The 10,000 CounterFact facts are a conflict-free subset of the counterfactual assertions. MEMIT computes a target hidden state for each fact by gradient descent on the probability of the new object, then spreads the residual over the critical MLP layers of the model and applies one least-squares update per layer. The paper reports editing times of 7.44 hours for MEMIT and 12.29 hours for ROME on 10,000 edits, against 98 seconds for MEND and about 29 minutes for fine-tuning.

## Remarks

The result is for a batch of edits applied to a model that has not been edited before. [[gupta2024model]] applies MEMIT one fact at a time, a different procedure, and finds gradual and catastrophic forgetting after about 1,400 edits in the run it reports. The paper limits its scope to directional subject-relation-object associations and does not cover spatial or temporal reasoning, mathematics, linguistic or procedural knowledge, or symmetric relations.
