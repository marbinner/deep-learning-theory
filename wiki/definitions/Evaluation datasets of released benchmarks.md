---
type: definition
kind: object
axis: data
summary: Public evaluation datasets — text classification, multiple-choice examination, summarization and question answering in the source — on which trained language models are scored, held out from the training data by construction.
source: "[[jiang2024investigating]]"
locator: "Section 3.2, Table 1"
review: draft
---

A benchmark's evaluation dataset, as used in [[jiang2024investigating]]: SST-2 (sentiment analysis), MMLU (57-subject multiple-choice examination), CNN And Daily Mail (summarization) and SQuAD V1 (reading comprehension), each with its published split and its standard evaluation protocol. The dataset is a held-out set: it is not part of the corpus the model is trained on, unless contamination puts it there. The definition names the datasets the statement is about and the way they are scored; it says nothing of how large or clean the training data is.

```quote
We focus our experiments on four natural language processing datasets to evaluate the performance of our pre-trained models: SST-2 (32), a sentiment analysis dataset; MMLU (12), a multi-task natural language understanding dataset; CNN And Daily News (24), a text summarization dataset that was also evaluated in the GPT-2 report (29); the Stanford Question Answering Dataset (SQuAD) dataset (30), which helps evaluating the reading comprehension abilities of the model.
```
