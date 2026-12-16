---
type: definition
kind: object
summary: "MQuAKE-cf is a dataset of counterfactual factual edits and multi-hop questions whose answers change as an entailed consequence of the edits."
axis: [data, target]
source: "[[zhong2023mquake]]"
locator: "Section 1 and Sections 2.3, 3.1 and 3.3"
review: draft
---

**MQuAKE-cf** is a diagnostic dataset for knowledge editing built from Wikidata. Each instance consists of a chain of two, three or four [[factual association|factual triples]], one or more counterfactual edits that replace an object in the chain, and three natural-language multi-hop questions about the head subject whose answer changes from the original tail object to the edited tail object. A desirable editor injects the edits and lets the model answer the multi-hop questions with the entailed new answer. The evaluation subset has 3,000 instances; the companion dataset MQuAKE-t uses real temporal updates instead of counterfactual edits.

```quote
Therefore, we propose MQuAKE (Multi-hop Question Answering for Knowledge Editing), a new benchmark for a more complete evaluation of knowledge-editing methods. Each example in MQuAKE consists of a multi-hop question (including $\{2,3,4\}$-hop questions) which corresponds to a chain of facts. When we edit one or a few facts in a chain, the edited model needs to propagate the change to entailed consequences of the edited facts.
MQuAKE includes a dataset MQuAKE-cf based on counterfactual edits, and another dataset MQuAKE-t of temporal knowledge updates to evaluate model editors on real-world changes.
```

## Remarks

The source filters out chains containing a single-hop fact that GPT-J cannot recall, and samples counterfactual objects from the same relation, so the dataset assumes the model can already answer every single-hop fact in the chain before editing. The source has revised the benchmark subset to remove knowledge conflicts between instances; this page uses the revised 3,000-instance subset described in Section 3.3.
