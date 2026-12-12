---
type: paper
title: "Nemotron-CC: Transforming Common Crawl into a Refined Long-Horizon Pretraining Dataset"
authors: ["Dan Su", "Kezhi Kong", "Ying Lin", "Joseph Jennings", "Brandon Norick", "Markus Kliegl", "Mostofa Patwary", "Mohammad Shoeybi", "Bryan Catanzaro"]
year: 2025
venue: "Proceedings of the 63rd Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), ACL 2025"
arxiv: "2412.02595"
doi: 10.18653/v1/2025.acl-long.123
summary: The paper that builds Nemotron-CC, a 6.3T-token English corpus from 99 Common Crawl snapshots, by classifier ensembling, synthetic rephrasing and reduced reliance on heuristic filters, and trains 8B models on it.
review: draft
---

## What it shows

- Nemotron-CC is built from the 99 Common Crawl snapshots CC-MAIN-2013-20 through CC-MAIN-2024-30 and holds 6.3T tokens: 4.4T globally deduplicated real tokens and 1.9T synthetically derived tokens; a 1.1T-token high-quality subset, Nemotron-CC-HQ, holds the highest-scoring real tokens and diverse question-answer synthetic pairs (Section 1, Section 2.4, Table 4).
- The pipeline extracts text with Justext, keeps only English with pycld2 and a FastText language classifier, deduplicates globally by fuzzy and exact substring deduplication, and applies heuristic filters only to the low-quality splits, not to the high-quality tokens that model-based classifiers mark (Section 2.1).
- Quality labelling ensembles three classifiers — two regression heads on Snowflake-arctic-embed-m embeddings fine-tuned on annotations scored by Mistral 8x22B-Instruct and Nemotron-340B-Instruct, and the DCLM fastText classifier — into 20 score buckets grouped into five quality levels by measured downstream performance of 8B models continued on each bucket (Section 2.2).
- Synthetic data is generated with the instruct version of Mistral NeMo 12B: low-quality documents are rephrased Wikipedia-style (336.3B tokens), and high-quality documents are rephrased Wikipedia-style (372.9B) and turned into diverse question-answer pairs, distilled passages, extracted knowledge and knowledge lists; over 1.8T synthetic tokens are produced, 336.3B from low-quality and 1.5T from high-quality documents (Section 2.3, Table 3).
- With 8B models trained for 1T tokens on a blend of 73% English Common Crawl and 27% fixed non-Crawl data, the 1.1T-token high-quality subset improves MMLU by 5.6 over DCLM, and the full 6.3T-token dataset matches DCLM on MMLU with about four times more unique real tokens (Section 3.2, Table 5).
- An 8B model trained for 15T tokens, 7.2T of them from this dataset under a two-phase curriculum, reaches MMLU 70.3 against Llama 3.1 8B's 65.3 in the paper's own evaluation setup, and a higher average across ten tasks (Section 3.2, Table 6, Appendix E).

## Limits

- The paper does not decontaminate the dataset and says so in its Limitations; it compares against models trained on possibly contaminated data.
- The comparison numbers for Llama 3.1 come from the authors' own lm-evaluation-harness setup and may not match Meta's reported numbers (Table 6 caption).
- The dataset was tried only on English text; the authors leave extension to other languages as future work (Section 6).
