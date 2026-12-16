---
type: definition
kind: property
summary: A model performs task learning when it learns a new mapping from the input-label pairs in the demonstrations, so that its prediction depends on the pairings and can follow a mapping not seen in pretraining.
source: "[[pan2023what]]"
locator: "Section 2"
review: draft
---

In a prompt of input-label demonstrations followed by a query input, a model performs **task learning** when it learns a new mapping from the input-label pairs in the demonstrations. Unlike [[Task recognition]], the prediction depends on which inputs are paired with which labels, and correct pairings are needed to follow a mapping that was not learned during pretraining.

```quote
Task learning (TL), on the other hand, characterizes how the model learns a new mapping from the input-label pairs through demonstrations.
Unlike TR, TL allows models to learn novel mappings and thus correct input-label pairs will be crucial.
```

## Remarks

- The source defines the two properties as the two ways a model can use in-context demonstrations; [[Task recognition]] is the use of the input distribution, the label set and the pretraining priors without the pairings.
- In the experiments of [[pan2023what]], task learning is isolated by replacing the natural prompts with minimal prompts and the labels with a random bijection to abstract characters, so that no task information is in the prompt template or the label semantics. The property itself does not require abstract labels: any prompt in which the model follows the demonstrated pairings instead of a prior is task learning.
