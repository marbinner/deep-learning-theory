---
type: paper
title: "How Do In-Context Examples Affect Compositional Generalization?"
authors: [Shengnan An, Zeqi Lin, Qiang Fu, Bei Chen, Nanning Zheng, Jian-Guang Lou, Dongmei Zhang]
year: 2023
venue: "Proceedings of the 61st Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers)"
arxiv: "2305.04835"
doi: 10.18653/v1/2023.acl-long.618
summary: "Builds CoFe, a test suite that converts COGS into in-context learning, finding that six GPT-series models depend on example selection: structural similarity, diversity and low complexity each help."
review: draft
---

## What it shows

- Converts the semantic-parsing benchmark COGS to in-context learning as CoFe: the test suite obeys a combination held-out principle and a primitive coverage principle — the two conditions a test case and its examples must satisfy — and the examples are chosen by a matching score over parse trees that ranks candidates by primitive coverage, structural similarity, diversity and complexity, with the primitive-coverage term weighted far above the others (Sections 2, 3).
- With only primitive coverage, all six GPT-series models lag behind a fine-tuned GPT2-Large on primitive substitution; adding a preference for structurally similar examples lets davinci outperform the fine-tuned baseline on primitive substitution (Section 2.3, Figure 3). With similarity, the best model, code-davinci-002, performs near-perfectly on the two low-level categories (Section 4.2, Table 1).
- Across five categories of held-out combinations and six models, structural similarity brings large gains; with it the best model is near-perfect on the low-level categories but still below 95 per cent on the high-level ones (Section 4.2, Table 1).
- Higher diversity among examples brings considerable gains on phrase recombination, and lower per-example complexity brings about 10 per cent more on it; neither changes the two recursive categories much (Section 4.3, Figures 6, 7).
- Two limitations remain: in-context examples are still required to match the linguistic structures of the test case even for models pretrained on large corpora, and recombination of fictional words is much weaker than that of commonly used ones (Section 5, Figures 8, 9).

## Limits

Everything is empirical, on one synthetic semantic-parsing test suite derived from COGS, with six GPT-series models at temperature 0, one run per setting, and the numbers of the paper read from its tables and figures. The test suite's structural factors are computed from parse trees whose grammar is known; the paper lists determining hidden structures without a known grammar as future work.
