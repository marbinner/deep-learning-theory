---
type: definition
kind: object
family: dataset
summary: "RefinedWeb, the Technology Innovation Institute's English pretraining corpus of about five trillion tokens of web text, filtered and deduplicated from Common Crawl, with a 600-billion-token extract released under ODC-By 1.0."
axis: data
source: "[[penedo2023refinedweb]]"
locator: "Abstract; Section 3; Table 1; Appendix A"
modality: text
task: "Language model pretraining: the examples are documents with no labels, and the corpus carries no prediction task of its own."
examples:
input-size: "One example is a single web page: a document of plain text of variable length, with the metadata of its origin in Common Crawl. The source states no fixed size for one example."
synthetic: no
review: draft
---

**RefinedWeb** is the English web corpus that [[penedo2023refinedweb]] build with their Macrodata Refinement (MDR) pipeline, a filtering and deduplication pipeline over [[Common Crawl]]: URLs are filtered first, against a blocklist of 4.6M domains and a score built from a curated list of words, and the high-quality sources that curated corpora draw on — Wikipedia, arXiv and the rest — are filtered out so that the corpus can be combined with them; then the main content of each page is extracted with trafilatura from the raw WARC files, documents whose top language score under the fastText classifier of CCNet falls below 0.65 are dropped, the document-wise quality heuristics of MassiveWeb and the paper's own line-wise corrections are applied, and the survivors are deduplicated twice, once fuzzily by MinHash over 9,000 hashes on 5-grams in 20 buckets of 450 hashes, and once exactly, by removing every token span of more than 50 consecutive tokens with a suffix array (Section 3). The stages together remove nearly 90% of the documents of Common Crawl, and what is left is a corpus of about five trillion tokens in about ten billion documents; the released extract is 600 billion tokens in the arXiv version of the paper and in the published abstract, body and Appendix A, and 500 billion in the published Table 1 and its proceedings abstract, a tenth of the full version (Table 1; Appendix A). The paper trains decoder-only language models of 1B, 3B and 7B parameters on it and finds them match the zero-shot performance of models trained on curated corpora with web data alone (Abstract; Section 4.2).

```quote
We introduce MDR (MacroData Refinement), a pipeline for filtering and deduplicating web data from CommonCrawl at very large scale. [...] Using MDR, we produce RefinedWeb, an English pretraining dataset of five trillion tokens based on web data only. We leverage strict filtering and stringent deduplication to uplift the quality of web data, distilling it down to a corpus matching the quality of aggregated corpora used to train state-of-the-art models. [...] We use the fastText language classifier of CCNet (Wenzek et al., 2020) at the document-level: [...] We remove documents for which the top language scores below 0.65 [...] We perform MinHash deduplication using 9,000 hashes per document, calculated over 5-grams and divided into 20 buckets of 450 hashes. [...] We remove any match of more than 50 consecutive tokens, using the implementation of Lee et al. (2022).
```

## Remarks

- The entry names the corpus and not the pipeline that makes it: MDR is the procedure of Section 3 of [[penedo2023refinedweb]], of which RefinedWeb is the product, and no property of the family records the stages. The catalogue has no entry of the family `dataset` for the pipeline, so `built-from` names none.
- `examples` is empty: the paper states no count of examples of the released extract — it describes RefinedWeb as about ten billion documents of five trillion tokens, and the extract it releases as 600 billion tokens, "a subset representing a tenth of the full version" (Appendix A) — and the card of the release on Hugging Face ([tiiuae/falcon-refinedweb](https://huggingface.co/datasets/tiiuae/falcon-refinedweb)) counts the documents of the extract, "about 1B instances (968M individual web pages)", which is a different thing from the tokens of the property. The card also says the extract "should contain 500-650GT depending on the tokenizer you use"; the paper gives 600GT (Appendix A).
- The licence is ODC-By 1.0 for the public extract, with the terms of use of Common Crawl on top of it (Appendix A, Distribution; the card of the release). The dataset family has no `license` property, so the licence is named here and not in a property.
- The corpus is English-only: the language filter keeps documents whose top language scores at least 0.65, and 58.20% of the documents of the processed Common Crawl data are English (Appendix D). The MDR pipeline can process every language, with the extraction language-agnostic and the filters tuned per language; the public extract draws only from the English version of the dataset, and the paper says nothing about releasing a multilingual version (Appendix A, Use; Appendix D).
- The corpus leaves out the sources that curated corpora draw on — arXiv, Wikipedia, GitHub, StackOverflow, Reddit, Hacker News, NIH Abstracts and United States Patents among them — so that it can be combined with them (Appendix G.1.3, Table 14).
- `task` and `classes` are empty because the corpus carries no labels: Appendix A answers "Is there a label or target associated with each instance?" with "No", and the card of the release says that no canonical split is provided. `input-size` is a description of one example and not a size: an example is one web page of variable length, and the source states no token count for one.
- `synthetic` is `no`: the examples are the pages of the web as crawled, not text that a program generated.
- The entry links [[Common Crawl]], the archive the corpus is built from, and does not link the models that were trained on it: [[Falcon 40B]] and [[Falcon 180B]] each give in their `data` property the share of their tokens that is RefinedWeb, while [[Phi-2]] names RefinedWeb as one of two sources of its web data and [[Falcon Mamba 7B]] says its web data is mainly from RefinedWeb, both without a share. The paper's own Falcon-RW models of the experiments (Appendix B) have no note of their own.
