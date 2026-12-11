---
type: definition
kind: object
family: dataset
axis: data
summary: "An 825.18 GiB English text corpus of 22 components — web text, books, papers, code, legal opinions, dialogue and email — that EleutherAI assembled for training large language models."
source: "[[gao2020pile]]"
locator: "Section 1; Table 1; Section 3.1"
modality: [text, code]
task: "Language modeling: the next token of a document; the paper scores models on the corpus by the negative log likelihood per UTF-8 byte (Section 3.1)."
examples: 211043181
input-size: "Documents of text of varying length, with no fixed size; the mean document size is 5.91 KiB (Table 1)."
synthetic: no
review: draft
---

**The Pile** is an English text corpus that EleutherAI assembled for training large language models: 825.18 GiB in 22 components, both established datasets and ones the paper introduces, combined by drawing documents at random with weights that give the higher-quality components up to three passes per epoch, for an effective size of 1254.20 GiB ([[gao2020pile]], Section 1 and Table 1). Pile-CC, a Common Crawl sample converted to text with jusText, is the largest component at 18.11% of the bytes, followed by PubMed Central (14.40%), Books3 (12.07%), OpenWebText2 (10.01%), ArXiv (8.96%) and GitHub (7.59%); the corpus is distributed as train, validation and test splits, the last two each 0.1% of the data (Section 3.1), and its datasheet counts 211,043,181 documents after the deduplication of its components ([[biderman2022datasheet]], Dataset Composition). The paper uses the corpus both to train language models and as a cross-domain benchmark, where models are scored by the negative log likelihood per UTF-8 byte (Section 3.1).

```quote
To address this need, we introduce the Pile: a $825.18$ GiB English text dataset designed for training large scale language models. The Pile is composed of 22 diverse and high-quality datasets, including both established natural language processing datasets and several newly introduced ones. In addition to its utility in training large language models, the Pile can also serve as a broad-coverage benchmark for cross-domain knowledge and generalization ability of language models.
```

## Remarks

- The title says 800GB and the abstract 825 GiB; the exact raw size is 825.18 GiB (Section 1, Table 1).
- The corpus is 97.4% English by fastText, and other languages were not filtered out of the data collected for it (Section 5.2).
- The GitHub component is source code, 7.59% of the bytes, and the datasheet lists its instances as code files, which is why `modality` names `code` as well as `text`.
- The components were deduplicated within OpenWebText2 and Pile-CC only, not across the Pile, and no overlap with downstream evaluation data was removed (Appendix D.2, D.3).
- The 211,043,181 examples are documents, as the datasheet counts its instances, not next-token pairs.
- The 211,043,181 documents are unweighted, and the sizes of the components are raw; weighting raises the total to the effective 1254.20 GiB of Table 1.
- The datasheet gives the release date, 1 January 2021, and the MIT License; the dataset family has no property for either.
