---
type: definition
kind: property
summary: "An edited model propagates a factual edit to entailed predictions when it answers questions whose answer should change as an entailed consequence of the edit consistently with the edited fact."
source: "[[zhong2023mquake]]"
locator: "Section 1"
review: draft
---

An edited model **propagates a factual edit to entailed predictions** when it answers a question whose answer should change as an entailed consequence of the edit with the answer that follows from the edited fact. The source states the requirement for chains of facts: after one or more facts in a chain are edited, the model has to use the updated knowledge to answer a multi-hop question about the chain. A model that recalls the edited fact itself but not the entailed answer does not propagate the edit.

```quote
Therefore, we propose MQuAKE (Multi-hop Question Answering for Knowledge Editing), a new benchmark for a more complete evaluation of knowledge-editing methods. Each example in MQuAKE consists of a multi-hop question (including $\{2,3,4\}$-hop questions) which corresponds to a chain of facts. When we edit one or a few facts in a chain, the edited model needs to propagate the change to entailed consequences of the edited facts.
```

## Remarks

The source contrasts this property with single-hop recall of the edited fact and with keeping unrelated knowledge unchanged, both of which existing benchmarks already measured ([[zhong2023mquake]], Sections 1 and 2.3). [[cohen2024evaluating]] tests closely related consequences under its Logical Generalization, Compositionality I and Compositionality II criteria in [[RippleEdits]].
