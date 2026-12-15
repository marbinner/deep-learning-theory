---
type: definition
kind: object
summary: A task for circuit discovery is a set of prompts on which a model's predictions have a noticeable pattern and a set of corrupted prompts on which the pattern is absent; the metric for the task is given with the dataset.
axis: [data, target]
source: "[[conmy2023towards]]"
locator: "Section 3, with Section 2.1"
review: draft
---

A **task** for circuit discovery is a set of prompts on which a model's predictions have a noticeable pattern and a set of corrupted prompts on which the pattern is absent; a metric for the task is given with the dataset, and Section 2.1 of the paper lists the metric of each of its tasks. The activations of the model on a forward pass on a corrupted prompt are the corrupted activations, as Section 2.3 of the paper defines them: an edge, a node or a set of them is scored by replacing its activation on a clean prompt with the corrupted one and measuring the change in the metric.

```quote
In all three cases, we assume that the ‘task’ being studied is defined by a set of prompts [...] on which the model’s predictions have a noticeable pattern [...] and a set of prompts [...] where this task is not present. We then use the activations of the models on a forward pass on the points [...] as corrupted activations (Section 2.3).
```

## Remarks

The source fixes the prompts and not the metric in its definition: its Section 2.1 gives the metric of each task with its dataset — the logit difference for IOI and for Docstring, the probability difference for Greater-Than, the mean squared error for the two tracr tasks and the negative log probability for the Induction task. The KL divergence is not one of these task metrics: it is what ACDC and subnetwork probing minimize against the whole model rather than a measure of the task, and [[hanna2024faithfulness]] run it as a loss alongside the task metric instead of in place of it. A pair of a clean and a corrupted prompt is called a prompt pair. The corrupted prompt is sometimes called the noise or the reference prompt.
