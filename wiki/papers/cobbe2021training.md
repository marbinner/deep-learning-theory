---
type: paper
title: "Training Verifiers to Solve Math Word Problems"
authors: [Karl Cobbe, Vineet Kosaraju, Mohammad Bavarian, Mark Chen, Heewoo Jun, Lukasz Kaiser, Matthias Plappert, Jerry Tworek, Jacob Hilton, Reiichiro Nakano, Christopher Hesse, John Schulman]
year: 2021
venue: "arXiv preprint"
arxiv: "2110.14168"
summary: Introduces GSM8K, a dataset of 8.5K grade-school math word problems, and trains verifiers that rank sampled solutions, which the paper reports scale better with data than finetuning.
review: draft
---

## What it shows

- Introduces GSM8K, a dataset of 8,500 grade-school math problems written by human problem writers, 7,500 for training and 1,000 for testing, each taking 2 to 8 steps to solve, with natural-language solutions that primarily involve elementary arithmetic (Section 2).
- Finetunes GPT-3 models of 3B to 175B parameters on GSM8K with a language-modeling objective; the 175B model significantly outperforms the smaller ones, and a 6B model that outputs the final answer without intermediate steps falls from 20.6% to 5.2% (Section 4.1, Figure 2).
- Trains verifiers to score candidate solutions, sampling 100 completions per problem and returning the highest-ranked one; on the full dataset 6B verification slightly outperforms a finetuned 175B model, which the paper describes as a boost equivalent to a 30x increase in model size (Section 6, Figure 5).
- Reports that token-level verifiers, which predict correctness after every token, beat solution-level ones, that adding the language-modeling objective is a strict improvement, and that a large generator with a small verifier beats the reverse (Section 4.3, Figure 6).
- Reports that residual dropout of 20% improves both finetuning and verification (Section 5.2, Figure 8).

## Limits

The paper contains no theorem: its results are measurements on GSM8K with GPT-3 family models, apart from the naive extrapolation it draws from them, and the 175B verification result is a single run while the others show the mean and standard deviation over three. Verifier labels come only from whether a solution reaches the correct final answer, so a solution with flawed reasoning that reaches the right answer is a false positive, which the paper notes (Section 4.2). The paper reports that verifier search stops helping beyond 400 completions per problem at the 6B scale (Section 5.1). The dataset's own error rate is estimated at 1.7% of problems with breaking errors or ambiguities (Appendix A).
