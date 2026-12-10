---
type: assumption
summary: The tasks are natural-language classification and multiple-choice benchmarks, and the prompt is a handful of input–label demonstrations from the task followed by the test input.
axis: data
source: "[[wei2023larger]]"
locator: "Section 2.1"
review: draft
---

The tasks are natural-language classification and reading benchmarks — the paper uses seven: SST-2, SUBJ, TREC, QQP, RTE, FP and ETHOS — and the model is prompted with $k$ input–label demonstrations per class, drawn from the training split of the dataset, followed by an evaluation input whose label is not shown. The demonstrations follow the "Input/Output" template of the paper, and the evaluation uses 100 randomly sampled examples per dataset.

```quote
We experiment on seven NLP tasks that have been widely used in the literature (Kim, 2014; Wang et al., 2018; Wang et al., 2019). [...] By default, we use $k=16$ in-context exemplars per class [...] For each natural language task, we use the version of the dataset that is available on HuggingFace (Lhoest et al., 2021), and we randomly choose in-context exemplars from the training set and evaluation examples from the validation set, following Min et al. (2022b).
```

## Remarks

- The assumption fixes the data of the prompt: natural-language inputs, labels that are natural-language targets unless the setup replaces them, and demonstrations drawn from the same dataset as the evaluation input.
- [[wei2023larger]] replace the natural-language targets with semantically unrelated ones ("foo"/"bar") in the SUL-ICL setup and flip a proportion of them in the flipped-label setup; those are changes to the labels of this setup, not to its data.
