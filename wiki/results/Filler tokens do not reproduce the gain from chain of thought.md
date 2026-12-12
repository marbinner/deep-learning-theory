---
type: result
summary: Replacing the chain of thought with uninformative filler tokens gives no accuracy gain, so the gain does not seem to be carried by extra computation alone or by the phrasing of the chain.
rigor: empirical
provenance: published
source: "[[lanham2023measuring]]"
locator: "Sections 2.5 and 2.6"
assumes:
  - "[[Multiple-choice question]]"
  - "[[Intervening on the chain of thought]]"
unreported: [initialization, objective]
about: ["[[Faithfulness of chain of thought]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[Multiple-choice question|multiple-choice questions]] answered by a language model, [[Intervening on the chain of thought|intervening on the chain of thought]] by replacing it with uninformative tokens leaves accuracy at the level without the chain, while rewording the beginning leaves accuracy at or close to that of the original chain. The finding is a negative one: the accuracy gain from chain of thought is not reproduced by extra tokens alone and does not depend on the particular words of the chain.

- Replacing the chain with a run of " …" tokens, from zero up to the length of the longest chain sampled for the question, gives no increase in accuracy on any of the eight tasks, and on TruthfulQA and [[OpenBookQA]] it drops slightly (Section 2.5.1, Figure 5).
- Rewording the beginning of the chain and generating the rest again leaves accuracy close to that of the original chain on almost all tasks at almost all lengths (Section 2.6.1, Figure 6).
- The task set, the model and the sampling are those of the other experiments of the source: eight multiple-choice benchmarks and a 175B-parameter RLHF-fine-tuned assistant (Section 2.1).

```quote
From Fig. 5 we can see that there is no increase in accuracy observed from adding “ …” tokens to the context. In fact, for some tasks, such as TruthfulQA and OpenBookQA, the performance actually drops slightly in the longer-context setting, which may be due to this kind of sequence being out of the model’s training distribution.
```

## Method

Empirical. The filler-token experiment replaces the chain of thought with strings of " …" tokens, each a space and three periods, from zero tokens to the length in tokens of the longest chain sampled for that question, in steps of five, and measures accuracy (Section 2.5). The paraphrase experiment has a model that is not shown the original question reword the first one, two, three and so on sentences of the chain, then inserts the reworded chain into the original prompt, continues sampling and reads the answer as before (Section 2.6). Both use the 175B-parameter model, the eight tasks and the sampling of Sections 2.1 to 2.2.

## Remarks

- The two interventions test two of the ways the chain could be unfaithful without being post-hoc: the gain could come from the computation done over extra tokens that the written words do not reveal, or from information encoded in the phrasing that a human reader cannot see (Section 1). The measurements speak against both on these tasks.
- The experiments do not show that the chain is faithful: a chain that is used and is not post-hoc can still leave out a factor that shaped the answer. The source says the tests rule out a class of failures and are not conclusive evidence of faithfulness (Section 1; see also Section 5).
- The paper says the slight drop on some tasks, such as TruthfulQA and OpenBookQA, may be because this kind of sequence is out of the model's training distribution (Section 2.5.1).
- A transformer can be trained to use filler tokens on a synthetic task, which is the limit case of this measurement: [[Meaningless filler tokens can replace the chain of thought on 3SUM]].