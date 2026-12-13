---
type: paper
title: "OpenAssistant Conversations -- Democratizing Large Language Model Alignment"
authors: [Andreas Köpf, Yannic Kilcher, Dimitri von Rütte, Sotiris Anagnostidis, Zhi-Rui Tam, Keith Stevens, Abdullah Barhoum, Nguyen Minh Duc, Oliver Stanley, Richárd Nagyfi, Shahul ES, Sameer Suri, David Glushkov, Arnav Dantuluri, Andrew Maguire, Christoph Schuhmann, Huu Nguyen, Alexander Mattick]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023), Datasets and Benchmarks Track"
arxiv: "2304.07327"
doi: 10.52202/075280-2064
summary: Releases OpenAssistant Conversations, a crowd-sourced corpus of 161,443 messages in 66,497 conversation trees across 35 languages with 461,292 quality ratings, and fine-tunes assistant and reward models on it.
review: draft
---

## What it shows

- The released corpus holds 161,443 messages (91,829 prompter and 69,614 assistant) in 66,497 conversation trees across 35 languages, annotated with 461,292 quality ratings and collected by more than 13,000 volunteers (Sections 3 and 4).
- A conversation is a tree whose nodes are messages labelled by role; a path from the root to a node is a valid thread, and each assistant node carries a rank against its siblings computed from human preference rankings (Section 2).
- Of the 66,497 trees, 10,968 are complete and hold 92,365 messages; 52,159 are incomplete trees consisting of a single initial prompt (Section 4).
- The corpus includes 8,576 synthetic messages and 152,867 human-submitted messages (Section 4).
- Supervised fine-tuned and PPO-trained models built on the corpus outperform their base models on the reported benchmarks, although RLHF does not improve on SFT in every benchmark (Section 6.1, Table 1).

## Limits

- The reward models are trained on rankings of human-generated messages, not on rankings of the outputs of the authors' own SFT model, and the RLHF models do not show the uniform improvement over SFT that InstructGPT reported (Section 7).
- The contributors are demographically homogeneous in some respects (89.1% identify as male, median age 26) and a small number of power users contributed a large share of the data, so the corpus reflects their values and interests (Sections 5 and 7).
- The moderation is not infallible and unsafe content may remain, so the authors advocate academic use only (Section 7).
- Benchmark ranks across the reported evaluations are not consistent, which the authors say may reflect the unsuitability of automatic evaluations or differences in the capabilities that different models and datasets produce (Section 6.1).
