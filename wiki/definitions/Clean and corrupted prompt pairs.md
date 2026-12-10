---
type: definition
kind: object
summary: A task for circuit discovery is a set of prompts on which a model's predictions have a noticeable pattern and a set of corrupted prompts on which the pattern is absent; the metric for the task is given with the dataset.
axis: [data, target]
source: "[[conmy2023towards]]"
locator: "Section 3"
review: draft
---

A **task** for circuit discovery is a set of prompts on which a model's predictions have a noticeable pattern and a set of corrupted prompts on which the pattern is absent; a metric for the task is given with the dataset (Section 2.1). The activations of the model on a forward pass on a corrupted prompt are the corrupted activations: an edge, a node or a set of them is scored by replacing its activation on a clean prompt with the corrupted one and measuring the change in the metric.

```quote
In all three cases, we assume that the ‘task’ being studied is defined by a set of prompts [...] on which the model’s predictions have a noticeable pattern [...] and a set of prompts [...] where this task is not present. We then use the activations of the models on a forward pass on the points [...] as corrupted activations (Section 2.3).
```

## Remarks

The source fixes the prompts and not the metric in its definition: the papers on this page use the logit difference between the correct and the incorrect token, the difference in probability between two sets of tokens, the mean squared error, the negative log probability of the correct token, or the KL divergence between the model's output distribution and the subgraph's. A pair of a clean and a corrupted prompt is called a prompt pair. The corrupted prompt is sometimes called the noise or the reference prompt.
