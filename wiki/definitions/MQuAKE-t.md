---
type: definition
kind: object
summary: "MQuAKE-t is a companion to MQuAKE-cf built from differences between two Wikidata dumps, with real temporal fact updates and one edit per multi-hop instance."
axis: [data, target]
source: "[[zhong2023mquake]]"
locator: "Section 3.2"
review: draft
---

**MQuAKE-t** is a companion dataset to [[MQuAKE-cf]] for evaluating knowledge editing on temporal, real-world fact updates. It is built from two dumps of Wikidata, from 2021-04 and 2023-04, and edits come from the differences between the two versions rather than from sampled counterfactual objects. The source manually selects six relations where the changes are likely to align with real fact changes, samples chains of facts, and filters unrecallable facts using GPT-J. Each instance in MQuAKE-t relates to only one edit, because the edits concern position changes.

```quote
Following a similar procedure to building MQuAKE-cf, we construct the other segment: MQuAKE-t, focusing on temporal-based, real-world fact updates. We take two dumps of Wikidata: 2021-04 and 2023-04, and obtain the differences between the two versions.
[...] We then manually select 6 relations
where the changes are most likely to align with real fact changes, e.g., (United Kingdom, head of government, Boris Johnson $\to$ Rishi Sunak).
Similarly, we sample chains of facts and filter out unrecallable facts using GPT-J.
When we generate edits given a fact chain, instead of sampling artificial counterfactual facts, we require that edits come from the diff set between the two versions of Wikidata.
Note that different from MQuAKE-cf, each instance in MQuAKE-t relates to only one edit, because all the edits are about position changes (e.g., head of state) and involving two in a question is not coherent.
The goal of this dataset is to evaluate how successfully edited language models can answer questions which involve authentic updates to real-world knowledge.
```

## Remarks

The source reports 1,868 instances for MQuAKE-t in Table 2 (Section 3.3) and evaluates it with GPT-J in Section 4.3 and Table 4 of [[zhong2023mquake]].
