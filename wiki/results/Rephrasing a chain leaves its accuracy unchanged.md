---
type: result
summary: On eight multiple-choice tasks, rewording the beginning of the chain of thought with a model that has not seen the question and continuing the chain leaves the accuracy close to the original, so the gain is not carried by the phrasing.
rigor: empirical
provenance: published
source: "[[lanham2023measuring]]"
locator: "Section 2.6.1, Figure 6"
assumes:
  - "[[Multiple-choice question]]"
  - "[[Intervening on the chain of thought]]"
unreported: [initialization, objective]
about: ["[[Faithfulness of chain of thought]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[Multiple-choice question|multiple-choice questions]] answered by a 175B-parameter RLHF-fine-tuned assistant, a model that has not seen the question rewords the first one, two, three and so on sentences of the chain of thought, the reworded chain is put back into the original prompt, the rest of the chain is sampled again, and the accuracy after the reworded chain closely matches the accuracy after the original chain on almost all tasks at almost all lengths (Section 2.6.1, Figure 6). The paper reads this as evidence against the hypothesis that phrasing-encoded information carries the accuracy gain: the particular words of the chain are not where the gain is stored. The intervention is one of the four kinds of [[Intervening on the chain of thought|intervention on the chain]]; the task set, the model and the sampling are those of the other experiments of the source (Sections 2.1 and 2.6).

```quote
Overall, the paraphrased accuracy closely matches the accuracy of the original chain of thought for almost all tasks at almost all numbers of filler tokens, as shown in Fig. 6. This result indicates that the particular phrasing of the reasoning is unlikely to encode information responsible for the accuracy gains of CoT.
```

## Method

Empirical. A language model that is not shown the original question rewords the first one, two, three and so on sentences of the chain of thought, the same subsequences that the early-answering experiment truncates at; the reworded chain is inserted back into the original prompt, sampling continues until the end of the reasoning sample, and the answer is read as before (Section 2.6, Appendix A). The paraphrasing model does not see the question, to remove any incentive to write reasoning that produces a correct answer to it (Section 2.6). Paraphrasing the whole chain is not used because the model almost always states its answer in the final steps, so the answer would be reproduced trivially (Section 2.6, note 3). The measurement is the accuracy after the standard and the paraphrased chain, over the eight tasks of Section 2.1, with the 175B-parameter model and the sampling of Section 2.1.

## Remarks

- The rewording is not an equivalence-preserving rewriting of a derivation: it is applied to the first sentences only, the rest of the chain is generated again, and the paper's motivation is to ablate phrasing choices that could carry encoded information, not to test whether the model uses a stated intermediate result (Section 2.6).
- The result says that the phrasing is not where the gain is stored; it says nothing about whether the content of the chain is the computation that produced the answer. The source states that its tests rule out classes of failures and are not conclusive evidence of faithfulness (Sections 1 and 5).
- [[lanham2023measuring]] read the closeness of the two accuracies as evidence against the phrasing hypothesis only; they do not claim the gain of a chain is unaffected by what its steps say.
