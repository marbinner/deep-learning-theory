---
type: paper
title: "SlimPajama-DC: Understanding Data Combinations for LLM Training"
authors: [Zhiqiang Shen, Tianhua Tao, Liqun Ma, Willie Neiswanger, Zhengzhong Liu, Hongyi Wang, Bowen Tan, Joel Hestness, Natalia Vassilieva, Daria Soboleva, Eric Xing]
year: 2023
venue: "arXiv preprint"
arxiv: "2309.10818"
summary: Studies how the combination of data sources in SlimPajama affects pretraining, discussing global and local deduplication and comparing seven source mixtures with 1.3B models, and extends the study to a 7B model with large-batch training.
review: draft
---

## What it shows

- Describes SlimPajama as the 1.2-trillion-token RedPajama corpus filtered and deduplicated to 627 billion tokens: documents under 200 characters are removed from every source except books and GitHub, and global MinHashLSH deduplication with a Jaccard threshold of 0.8 over lowercased 13-grams removes duplicates within and between the seven sources, cutting 49.6% of the bytes (Abstract; Sections 2.3.1 and 2.3.2; Table 2).
- Trains seven data combinations with a 1.3B-parameter Cerebras-GPT model with ALiBi and SwiGLU, each on 330 billion tokens, and evaluates them on the Hugging Face leaderboard (ARC, HellaSwag, MMLU, TruthfulQA) and on a further set of zero- and few-shot benchmarks (Sections 3, 4.1, 5.1, 5.2; Tables 3, 4, 5, 6).
- Finds that the average over the four leaderboard benchmarks is 40.0 for DC-6, the full seven-source mixture, against 38.0 for a RedPajama-1.3B model trained on the same 330 billion tokens, and that DC-1, Common Crawl alone, scores highest on ARC and MMLU and lowest on TruthfulQA among the seven configurations; on the wider benchmark set of Table 6, among the seven 1.3B configurations the RefinedWeb-only DC-7 has the highest average at 58.9 and DC-6 the second at 58.4, while the 7B LBS model in the same table scores 63.4 (Section 5.1, Table 5; Section 5.2, Table 6).
- Reads the comparison of configurations as evidence that global deduplication across sources and more diverse source combinations improve average accuracy (Sections 1, 2.3.2 and 5.1).
- Defines the risk of random guessing score (RRGS) as one minus the mean absolute distance of the MMLU sub-item scores from the 25% guessing baseline, and reports it for the seven configurations (Section 5.2, Eq. 2, Table 7).
- Extends the study to a 6.7B-parameter MPT model trained with a batch size of 14.3 million on a 1.34-trillion-token mixture that adds RedPajama Common Crawl, S2orc and Stack-Markdown to SlimPajama, and reports its throughput and benchmark scores (Appendix C; Tables 6, 10, 11, 12).

## Limits

- The controlled comparison is at one model scale, 1.3B parameters, and one token budget, 330 billion tokens; the 7B run of Appendix C changes the data mixture and the architecture at the same time as the scale, so it does not isolate the effect of scale.
- The configurations that the paper compares differ in both the number of sources and their proportions, so the conclusion that more diverse combinations are better is drawn from configurations that vary on more than one axis (Table 3).
- The paper reports the corpus size both as 627 billion tokens (Abstract, Section 2.1, Section 6.1) and as 637 billion in the totals of Table 1 and Table 8, whose per-source counts sum to 637 billion; it does not reconcile the two.
