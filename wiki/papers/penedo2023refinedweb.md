---
type: paper
title: "The RefinedWeb Dataset for Falcon LLM: Outperforming Curated Corpora with Web Data Only"
authors: [Guilherme Penedo, Quentin Malartic, Daniel Hesslow, Ruxandra Cojocaru, Hamza Alobeidli, Alessandro Cappelli, Baptiste Pannier, Ebtesam Almazrouei, Julien Launay]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023), Datasets and Benchmarks Track, pages 79155-79172"
arxiv: "2306.01116"
doi: "10.52202/075280-3464"
summary: "RefinedWeb, a five-trillion-token English web-only pretraining corpus filtered and deduplicated from Common Crawl, with a 600B-token extract released publicly."
review: draft
---

## What it shows

- RefinedWeb, an English pretraining dataset of five trillion tokens taken from Common Crawl alone, built by the Macrodata Refinement (MDR) pipeline: URL filtering against a blocklist and a word-scored list, text extraction with trafilatura, language identification with the fastText classifier of CCNet, the document-wise quality heuristics of MassiveWeb with new line-wise corrections, and then fuzzy MinHash deduplication followed by exact substring deduplication, applied to 100 parts of the crawl and across dumps (Section 3).
- The pipeline removes nearly 90% of the documents of Common Crawl: about 50% are discarded for not being English, 24% of the rest for insufficient quality and 12% for being duplicates (Section 3, Figure 2).
- Models trained on RefinedWeb alone match the zero-shot performance of models trained on curated corpora: at 1B and 3B parameters trained to optimality on 27B and 60B tokens, RefinedWeb beats C4, OSCAR-21.09, OSCAR-22.01 and The Pile on a six-task aggregate, and at 1B and 7B parameters trained on 350B tokens the RefinedWeb models match the GPT-3 series while the models trained on The Pile stay behind (Section 4.2, Table 4, Figures 1 and 3).
- Deduplication helps every corpus it is applied to, while filtering heuristics need source-dependent tuning: with 1B-parameter models, filtering raises the aggregate score on OSCAR-21.09, C4 and The Pile and lowers it on OSCAR-22.01, whereas deduplication, applied alone to the four corpora for which it can be run independently, raises it on all four — the combined filtering-and-deduplication row raises it on all five, RefinedWeb included (Section 4.3, Table 5).

## Limits

- The dataset the paper describes is the full 5,000B-token corpus, which is not distributed; what is released is a 600B-token random extract, and every experiment of the paper samples from that extract or from earlier development versions of it (Appendix A, "Does the dataset contain all possible instances or is it a sample...").
- The corpus is English-only and strips the sources that curated corpora use — arXiv, Wikipedia, GitHub, StackOverflow, Reddit, Hacker News, NIH Abstracts, United States Patents — so that it can be combined with them; Appendix D describes a multilingual version of the pipeline without saying whether it is released (Appendix G.1.3).
- The paper states no licence for the full corpus and reports the toxicity of the extract only under the Perspective API definition of toxicity, which "fails to include concerns about social biases or harmfulness" (Appendix A, Distribution; Section 5; Appendix B).
- Deduplication cannot be applied to RefinedWeb independently of the filtering in the paper's pipeline, so its ablation of deduplication alone is missing for RefinedWeb and is reported for the other corpora only (Table 5).
