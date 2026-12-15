---
type: paper
title: "Do RAG Systems Really Suffer From Positional Bias?"
authors:
  - Florin Cuconasu
  - Simone Filice
  - Guy Horowitz
  - Yoelle Maarek
  - Fabrizio Silvestri
year: 2025
venue: Proceedings of the 2025 Conference on Empirical Methods in Natural Language Processing, 28010–28024
arxiv: "2505.15561"
doi: 10.18653/v1/2025.emnlp-main.1422
summary: Finds that positional bias shapes relevant and distracting passages alike in controlled RAG prompts, but is marginal in real retrieval pipelines because hard distractors crowd the favored positions.
review: draft
---

## What it shows

- In controlled prompts built from retrieved passages, rotating a single relevant passage among weak distractors gives a U-shaped accuracy curve for Qwen 2.5 7B, and rotating a single hard distractor gives a parallel U-shaped distracting effect: a hard distractor at the beginning or end has a distracting effect of 36–44%, against 28–34% in the middle (Section 4, Figure 2).
- Placing a hard distractor lowers accuracy by about 6 points on average against weak distractors only, with a more pronounced drop at position 5 than at position 3, which the authors read as positional preference amplifying the harm of distracting content (Section 4, Table 1).
- Strong retrieval pipelines put highly distracting passages in the top ranks: over 60% of queries have at least one hard distractor (distracting effect above 0.8) among the top-10 passages of a dense retriever, and stronger retrieval pipelines have higher distracting effect (Section 3, Figure 1 and Appendix Table 4).
- In realistic RAG prompts built from the top-5 passages of four retrieval pipelines, arranging passages by their positional preference, by relevance, or by distraction does not give accuracy significantly different from random shuffling, across four instruction-tuned models (Section 5, Tables 2 and 3).
- The authors conclude that the benefit of placing relevant passages at favored positions is counterbalanced by placing highly distracting passages there too, so improving retrieval quality and distraction robustness matters more than passage positioning (Sections 5 and 6).

## Limits

The experiments are factoid question answering on PopQA, Natural Questions and TriviaQA, with English models and LLM-as-a-judge evaluation using Claude 3.7 Sonnet. The authors report only the controlled and real RAG settings of this paper and leave multi-hop question answering, fact verification and other languages to future work. The paper measures accuracy and distracting effect rather than attention weights, so it does not test whether the positional effect is mediated by the attention on a document.
