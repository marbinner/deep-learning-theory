---
type: paper
title: "The Invisible Leash: Why RLVR May or May Not Escape Its Origin"
authors:
  - "Fang Wu"
  - "Weihao Xuan"
  - "Danny Xing"
  - "Ximing Lu"
  - "Mingjie Liu"
  - "Yi Dong"
  - "Zaid Harchaoui"
  - "Yejin Choi"
year: 2025
venue: "arXiv preprint"
arxiv: "2507.14843"
summary: "Measures question-level changes in observed verified successes before and after RLVR under matched sampling budgets and defines preservation, expansion and shrinkage of empirical support."
review: draft
---

## What it shows

- Defines question-level solution accessibility at a probability resolution epsilon and empirical support under a finite sampling budget, then classifies each question as preserved, expanded, shrunk or out of support by pairing verified successes of the base and RLVR models at the same budget (Section 2, Definitions 1 to 3).
- Reports that across its model-level benchmark aggregates, questions that lose a verified success outnumber those that gain one at the stated sampling budgets, even while pass@1 improves, on mathematics and non-mathematics tasks (Section 1 and Section 3, Table 1).
- Derives the KL projection of a fixed reference distribution onto binary reward consistency and shows that this reweighting keeps the exact set of correct completions and never lowers expected pass@k, while it can move correct mass across a positive probability threshold (Section F.1, Proposition F.1 and Corollary F.2).
- Gives the exact one-sided binomial upper confidence bound on a question's success probability after zero verified successes in a fixed number of samples and applies it to an example with 8,192 samples (Section F.2).
- Reports that some RLVR models increase average token-level entropy while reducing final-answer entropy (Sections 1 and 4).

## Limits

The empirical support depends on the sampling budget, decoding protocol, verifier and evaluated question set; a question outside the observed support is not proved unsolvable (Section 2.1 and Section F.2). The reweighting result assumes a fixed reference distribution and the KL-regularized binary-reward tilt, so it does not describe arbitrary changes to the policy during RLVR training (Section F.1).
