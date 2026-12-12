---
type: definition
kind: object
family: dataset
axis: data
summary: An open corpus of 3T tokens of English text, from six sources — Common Crawl, GitHub, Reddit, Semantic Scholar, Project Gutenberg and Wikipedia — used to pretrain the OLMo language models.
source: "[[soldaini2024dolma]]"
locator: "Abstract; Section 1; Table 1"
modality: text
task: "Language model pretraining: the documents of the corpus are the inputs, with no labels; the paper trains a decoder-only model on next-token prediction."
examples: 4.367e9
input-size: "Documents of plain text of varying length, with no fixed size; the tokens are counted with the LLaMA tokenizer (Table 1)."
synthetic: no
review: draft
---

**Dolma** is a corpus of English text — 3,059 billion tokens in 4,367 million documents, counted with the LLaMA tokenizer ([[soldaini2024dolma]], Table 1) — curated by the Allen Institute for AI to support language model pretraining research, and the corpus that the OLMo family of open language models is trained on. Its documents come from six sources that are commonly seen in large-scale pretraining and publicly accessible: web text from Common Crawl (2,479 billion tokens), code from GitHub via The Stack (411B), posts from Reddit (89B), open-access academic papers from Semantic Scholar via peS2o (70B), public-domain books from Project Gutenberg (6.0B) and encyclopedic materials from Wikipedia and Wikibooks (4.3B). The web, code and Reddit subsets are filtered and deduplicated as the paper describes: the web subset with language identification, quality heuristics, toxicity and PII filters and three stages of deduplication; the code subset with quality and PII filters, starting from the Stack's already-deduplicated version; and the Reddit subset with language, quality, toxicity and PII filters and document-level deduplication. The paper checks its curation choices with data ablations: 1.2-billion-parameter decoder-only models from the OLMo family, trained up to 150 billion tokens, are compared on a suite of eight evaluation datasets. The peS2o papers are used as they were released, the Project Gutenberg books are filtered for English and deduplicated by title, and the Wikipedia and Wikibooks dumps are extracted with WikiExtractor and length-filtered. The released corpus is licensed ODC-BY.

```quote
To facilitate scientific research on language model pretraining, we curate and release Dolma, a three-trillion-token English corpus, built from a diverse mixture of web content, scientific papers, code, public-domain books, social media, and encyclopedic materials. [...] We release the Dolma Corpus, a diverse, multi-source collection of 3T tokens11 1 We follow the definition of “token” as a subword obtained using a tokenizer (such as LLaMA’s or GPT-NeoX’s), which is distinct from “word”, as in a unit of text as defined by the Unicode text segmentation standard. across over 4B documents acquired from 6 different data sources that are (i) commonly seen in large-scale language model pretraining and (ii) made accessible to the general public.
```

## Remarks

- The numbers above are for Dolma v1.6, the version the paper describes. The Hugging Face release page lists later versions: v1.7, released 2024-04-15, which adds Refined Web, StarCoder, arXiv, StackExchange, Flan, CC News, [[OpenWebMath]], Algebraic Stack and MegaWika to the mixture; the paper describes none of these, and their counts are not part of this definition.
- The examples are documents, not next-token pairs: the corpus carries no labels, and what a model trained on it predicts is fixed by the training run and its loss, not by the corpus. The token counts of Table 1 are counted with the LLaMA tokenizer, so they are not comparable with a count by another tokenizer.
- The corpus is English-only by design, and its curation decisions were validated only with 1.2-billion-parameter dense autoregressive transformer models trained up to 150 billion tokens each.
- The dataset family has no `license` property; the licence is ODC-BY, released 2024-04-15 per the Hugging Face release page and named in the paper's conclusion.
