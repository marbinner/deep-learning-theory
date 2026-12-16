---
type: definition
kind: object
family: dataset
summary: The dataset of 400 million image-text pairs collected from the internet on which OpenAI's CLIP models were pretrained.
aliases: [WIT]
axis: data
source: "[[radford2021learning]]"
locator: "Section 2.2"
modality: [image, text]
examples: 4e8
synthetic: no
review: draft
---

**OpenAI-WIT** is the dataset of 400 million image-text pairs that [[radford2021learning]] collected from publicly available sources on the internet to pretrain the CLIP models (Section 2.2). The authors search for pairs whose text contains one of 500,000 queries, approximately class-balanced by including up to 20,000 pairs per query, and refer to the dataset as WIT for WebImageText.

```quote
A major motivation for natural language supervision is the large quantities of data of this form available publicly on the internet. Since existing datasets do not adequately reflect this possibility, considering results only on them would underestimate the potential of this line of research. To address this, we constructed a new dataset of 400 million (image, text) pairs collected form a variety of publicly available sources on the Internet. To attempt to cover as broad a set of visual concepts as possible, we search for (image, text) pairs as part of the construction process whose text includes one of a set of 500,000 queries.11
[...]
The base query list is all words occurring at least 100 times in the English version of Wikipedia. This is augmented with bi-grams with high pointwise mutual information as well as the names of all Wikipedia articles above a certain search volume. Finally all WordNet synsets not already in the query list are added. We approximately class balance the results by including up to 20,000 (image, text) pairs per query. The resulting dataset has a similar total word count as the WebText dataset used to train GPT-2. We refer to this dataset as WIT for WebImageText.
```
