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

On CounterFact, [[MEMIT]] inserts 10,000 associations in one batch into GPT-J (6B) and into [[GPT-NeoX-20B|GPT-NeoX (20B)]]; on zsRE it does so on GPT-J. On 10,000 CounterFact facts, MEMIT reaches an [[editing score]] of 85.8 in GPT-J, with efficacy 98.9%, paraphrase success 88.6% and neighbourhood success 73.7%; in GPT-NeoX it reaches 82.0, with 97.2%, 82.2% and 70.8%. In GPT-J, sequential ROME scores 50.3, fine-tuning with weight decay 67.6 and MEND 23.1. The paper reports that, in GPT-J, MEMIT's score is higher than every baseline at 10,000 edits (Table 2), and that fine-tuning with weight decay does well on the probability-based metrics but suffers from complete generation failure, indicating significant model damage.

```quote
We develop MEMIT, a method for directly updating a language model with many memories, demonstrating experimentally that it can scale up to thousands of associations for GPT-J (6B) and GPT-NeoX (20B), exceeding prior work by orders of magnitude.
```

## Method

MEMIT inserts $n$ counterfactuals for $n$ up to 10,000, from CounterFact's 21,919 factual statements after facts that modify the same (subject, relation) prefix to different objects are filtered out as conflicts (Section 5.2.2). MEMIT computes a target hidden state for each fact by gradient descent on the probability of the new object (Eqn. 16), then spreads the residual over the critical MLP layers of the model and applies one least-squares update per layer (Eqn. 14). The paper reports, for 10,000 edits on GPT-J, editing times of about 7.44 hours for MEMIT (0.90 hr of updates after 6.54 hr of computing the target vectors) and 12.29 hours for ROME, against 98 seconds for MEND and 0.48 hours for fine-tuning (Appendix B).

## Remarks

The result is for a batch of edits applied to one model at once. [[gupta2024model]] edits GPT-J with MEMIT one fact at a time, leaving the batched procedure to future work, and finds two phases of forgetting: the catastrophic forgetting phase begins after approximately 1,400 edits, in a run of 2,000 CounterFact edits on GPT-J. The paper limits its scope to directional subject-relation-object associations and does not cover spatial or temporal reasoning, mathematics, linguistic or procedural knowledge, or symmetric relations.
