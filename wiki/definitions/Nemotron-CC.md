---
type: definition
kind: object
family: dataset
summary: "NVIDIA's 6.3-trillion-token English pretraining corpus of Common Crawl: 4.4T globally deduplicated real tokens scored by an ensemble of quality classifiers and 1.9T tokens rephrased or transformed by a language model."
axis: data
source: "[[su2025nemotron]]"
locator: "Section 1, Section 2.2 and Section 2.4"
modality: text
task:
examples:
classes:
input-size:
synthetic: no
review: draft
---

**Nemotron-CC** is an English pretraining corpus that [[su2025nemotron]] build from the 99 Common Crawl snapshots CC-MAIN-2013-20 through CC-MAIN-2024-30: 6.3 trillion tokens in all, 4.4 trillion globally deduplicated real tokens and 1.9 trillion synthetically derived tokens, of which the real tokens carry a quality score from an ensemble of three model-based classifiers grouped into five quality levels (Sections 2.1 and 2.2); the paper builds it as "the best English Common Crawl pretraining dataset for LLMs" (Section 2) and evaluates it by training standard 8B-parameter transformer LLMs on it (Section 3). A 1.1-trillion-token high-quality subset of it is named Nemotron-CC-HQ.

```quote
We propose a method for transforming English Common Crawl into a 6.3T token long-horizon pretraining dataset, consisting of 4.4T globally deduplicated original tokens and 1.9T synthetically generated tokens. [...] Combining the techniques above to the 99 snapshots CC-MAIN-2013-20 through CC-MAIN-2024-30 of Common Crawl, we create a 6.3T token dataset (Nemotron-CC), consisting of 4.4T globally deduplicated tokens and 1.9T synthetically derived tokens. [...] To enable a fairer comparison over relatively short token horizons, we thus also consider a 1.1T token high quality subset of our data (Nemotron-CC-HQ), consisting of just the highest-scoring real and diverse QA pairs synthetic data.
```

## Remarks

- The pipeline (Section 2): text is extracted with Justext and kept as English by pycld2 and a FastText language classifier; global fuzzy and exact substring deduplication follows; heuristic filters are applied only to the low-quality splits, not to the high-quality tokens that model-based classifiers mark. Quality scoring ensembles three classifiers — two regression heads on Snowflake-arctic-embed-m embeddings fine-tuned on educational-value annotations scored by Mistral 8x22B-Instruct and Nemotron-340B-Instruct, and the DCLM fastText classifier — into 20 score buckets, which are grouped into the five quality levels high, medium-high, medium, medium-low and low by the downstream performance of 8B models continued on each bucket (Section 2.2, Table 2). The 1.9T synthetic tokens come from the instruct version of Mistral NeMo 12B: Wikipedia-style rephrasing of low-quality documents (336.3B tokens) and of high-quality documents (372.9B), and diverse question-answer pairs, distillation, knowledge extraction and knowledge lists from high-quality ones (Section 2.3, Table 3).
- The paper reports the 1.1T-token high-quality subset Nemotron-CC-HQ as a separate dataset, and the released corpus on Common Crawl's site is split by the partitions `quality` (the five levels) and `kind` (actual or synthetic); the note describes the full corpus, and the subset is named in the statement.
- `examples` is left empty: the source counts the corpus in tokens — 6.3T in all, 4.4T deduplicated real and 1.9T synthetic (Section 2.4, Table 4) — and gives no number of documents or web pages for it.
- `task` is left empty: the paper names no prediction task for the corpus; it calls it a pretraining dataset for LLMs (Section 2) and evaluates it by training standard 8B-parameter transformer LLMs on it (Section 3), without stating the objective those runs minimize.
- `classes` and `input-size` are left empty: the corpus carries no labels, and neither source states a fixed input size; the corpus is a set of text documents of variable length.
- `synthetic` is `no` although 1.9T of the 6.3T tokens are synthetically derived: the corpus is collected web text that a pipeline filters, scores and rephrases, not data generated from scratch.
- The dataset is released under the Common Crawl Terms of Use, hosted on Common Crawl's site (Section 1 and [the dataset page](https://data.commoncrawl.org/contrib/Nemotron/Nemotron-CC/index.html)); the reference implementation is released as part of the Apache 2.0 NeMo Curator library, and the quality classifier models are released separately, linked from the paper's footnote to two Hugging Face model pages.
