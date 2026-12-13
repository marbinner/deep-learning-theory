---
type: paper
title: "PutnamBench: Evaluating Neural Theorem-Provers on the Putnam Mathematical Competition"
authors: [George Tsoukalas, Jasper Lee, John Jennings, Jimmy Xin, Michelle Ding, Michael Jennings, Amitayush Thakur, Swarat Chaudhuri]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024 Datasets and Benchmarks Track)"
arxiv: "2407.11214"
doi: 10.52202/079017-0368
summary: The paper that introduces PutnamBench, 1692 hand-built formalizations of 640 Putnam competition problems in Lean 4 and Isabelle, 412 of them also in Coq, and evaluates neural and symbolic theorem-provers on it.
review: draft
---

## What it shows

- PutnamBench is a multi-language benchmark of 1692 hand-constructed formalizations of 640 theorems from the William Lowell Putnam Mathematical Competition: all problems are formalized in Lean 4 and Isabelle, 412 in Coq (Abstract; Section 3).
- Roughly 60% of the Putnam problems require exhibiting a closed-form solution together with a proof, so the benchmark factors the solution out of the theorem statement and offers two tasks (Section 3, "Factored Solutions").
- In evaluations reported in the paper, GPT-4o, COPRA, ReProver, DSP, Sledgehammer, Tactician and CoqHammer together solve at most 6 of the problems (Section 4.2, General Analysis).

## Limits

- The paper reports evaluations of 2024 methods; [[ren2025deepseek]] later reports solving 47 of the 658 Lean 4 problems of a newer release of PutnamBench, with a sample budget of 1024.
- The Coq formalizations cover a substantial subset (412 of 640), not all problems.
