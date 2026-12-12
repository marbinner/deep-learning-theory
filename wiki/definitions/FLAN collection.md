---
type: definition
kind: object
family: dataset
summary: "The 62 datasets of Google Research's FLAN, each of them recast as a task described by one of ten hand-written natural-language instruction templates, mixed into one corpus for instruction tuning."
axis: data
source: "[[wei2022finetuned]]"
locator: "Section 2.1"
modality: text
task: "the answer to the instruction that describes the task: a class for a classification task, a text passage for a generation task"
examples:
classes:
input-size:
synthetic: no
review: draft
---

The **FLAN collection** is the mixture of 62 datasets that Google Research took from those publicly available on Tensorflow Datasets and recast as tasks described by natural-language instructions, for the instruction tuning of its model FLAN ([[wei2022finetuned]], Section 2.1). The datasets are language understanding and language generation tasks of twelve task clusters, from natural language inference and reading comprehension to translation, struct-to-text and summarization, and the authors hand-wrote for each of them ten unique instruction templates, up to three of which turn the task around, asking for the output in place of the input; every example of a dataset is formatted by one of its templates chosen at random, and for a classification task the input carries the token `OPTIONS` followed by the list of the classes of that task (Section 2.3). The examples are the datasets' own and are not generated, although the instructions around them are written; the instruction tuning that reads the collection limits each dataset to 30,000 training examples and mixes the datasets with an examples-proportional scheme, which is a property of that run and not of the datasets.

```quote
As creating an instruction tuning dataset with many tasks from scratch would be resource-intensive, we transform existing datasets from the research community into an instructional format. We aggregate 62 text datasets that are publicly available on Tensorflow Datasets, including both language understanding and language generation tasks, into a single mixture. [...] For each dataset, we manually compose ten unique templates that use natural language instructions to describe the task for that dataset. While most of the ten templates describe the original task, to increase diversity, for each dataset we also include up to three templates that "turned the task around," (e.g., for sentiment classification we include templates asking to generate a movie review).
```

## Remarks

- The collection has no size of its own: the paper gives the 62 datasets and the twelve clusters, and names the datasets of each cluster in its Appendix G. The number of examples is not a property of the datasets, since the instruction-tuning run of [[wei2022finetuned]] limits every dataset to 30,000 training examples and samples from them with an examples-proportional mixing rate (Section 2.4), so `examples` is left empty.
- The datasets are existing ones that the paper transforms and does not generate, so `synthetic` is no; the instruction templates around them are written by the authors of the paper.
- The output space of a task of the collection is either one of several classes or free text (Section 2.3), so `classes` is left empty: no number of classes belongs to the collection, and the classes are those of each dataset on its own.
- The paper introduces the collection as the data of one experiment, and the model it trained on it, FLAN, is the instruction-tuned version of the 137-billion-parameter decoder-only language model LaMDA-PT (Section 2.4); the paper gives the datasets by their task type and their templates, and states no size, licence or release of the collection itself.
