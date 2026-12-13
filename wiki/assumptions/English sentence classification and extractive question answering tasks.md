---
type: assumption
summary: The training set is a collection of English sentence and sentence-pair classification tasks or of extractive question answering tasks, each with its own labelled examples.
axis: data
source: "[[wang2018glue]]"
locator: "Sections 1 and 3"
review: draft
---

The data is a set of natural-language tasks of two kinds: sentence and sentence-pair classification, where each example is a single English sentence or a pair of them and the label is a class — except STS-B, which the source reports as a regression task — and extractive question answering, where each example is a question and a passage and the answer is a span of the passage. The tasks come from annotated datasets of the field; the classification tasks are those of [[GLUE]], and the question answering task is [[SQuAD]], which [[chen2020lottery]] names as a downstream task beside the nine GLUE tasks (Section 3). The condition fixes the data only; the model, the objective and the optimizer are separate parts of the setup.

```quote
GLUE is centered on nine English sentence understanding tasks, which cover a broad range of domains, data quantities, and difficulties. [...] A suite of nine sentence or sentence-pair NLU tasks, built on established annotated datasets and selected to cover a diverse range of text genres, dataset sizes, and degrees of difficulty.
```

## Remarks

- The condition is the general form of the data of the BERT fine-tuning experiments that [[chen2020lottery]] runs: the nine tasks of [[GLUE]] and SQuAD v1.1 (Section 3).
- It says nothing about how many examples each task has: the tasks of [[GLUE]] range from 634 examples (WNLI) to 393k (MNLI), and the source of this condition reports the range in its Table 1.
