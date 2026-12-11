---
type: definition
kind: object
family: dataset
summary: "The curated web-text corpus of the DataComp for language models benchmark: DCLM-baseline, 3.8T tokens of documents filtered out of a 240T-token Common Crawl pool, on which a 7B model reaches 64% on 5-shot MMLU."
axis: data
source: "[[li2024datacomp]]"
locator: "Abstract, Section 3.1, Section 5 and Appendix U"
modality: text
task: "the next token of a document, as in self-supervised next-token prediction"
examples: 3e9
classes:
input-size:
synthetic: no
review: draft
---

**DCLM** (DCLM-baseline) is the pretraining corpus that [[li2024datacomp]] curate as the baseline of their DataComp for language models benchmark: about 3 billion documents, 3.8T tokens of web text filtered out of DCLM-Pool, the benchmark's unfiltered pool of 240T tokens extracted from all Common Crawl data before 2023. A model trained on it with self-supervised next-token prediction reaches 64% on 5-shot MMLU at 7B parameters.

```quote
We also release DCLM-baseline, a 3.8T token high-quality dataset from our pool that yields better models than prior datasets. [...] The subset DCLM-baseline contains approximately 3B documents. [...] We do not provide any labels associated with the samples, as they are used to pretrain language models by performing self-supervised next-token prediction.
```

## Remarks

- The name covers two corpora that this note keeps apart: DCLM-Pool, the unfiltered pool of 200B documents (240T GPT-NeoX tokens, 370TB gzipped) from 5.1M Common Crawl WARC dumps of 2013–2022, and DCLM-baseline, the filtered subset named above. The construction of the subset is heuristic filtering after RefinedWeb, Bloom-filter deduplication, and a fastText classifier trained on OpenHermes 2.5 and ELI5 data that keeps the top 10% of documents by score.
- The target is the next token of a document: the dataset carries no labels (Appendix U, Q9), and the benchmark trains models with the next-token objective on sequences of 2048 tokens. The property `task` names this target; the classes and the input size are left empty because the source states neither a label space nor a fixed input size — documents are packed into sequences of 2048 tokens at training time.
- The paper reports the subset as 3.8T tokens (Section 2) and, in the scale-up experiment, as combined with StarCoder and ProofPile2 into a 4.1T-token set on which a 7B model is trained for 2.5T tokens (Section 5); the 64% MMLU figure is for a 7B model trained on 2.6T tokens of DCLM-baseline with those two additions (abstract). The paper does not state the share of each language in the corpus beyond it being web text, and it notes that models trained on it do not perform as well on code and math.