---
type: paper
title: "Length-Controlled AlpacaEval: A Simple Way to Debias Automatic Evaluators"
authors: [Yann Dubois, Balázs Galambosi, Percy Liang, Tatsunori B. Hashimoto]
year: 2024
venue: "COLM 2024"
arxiv: "2404.04475"
review: draft
summary: Describes AlpacaEval, which scores instruction-following models by an LLM judge's win rate over a reference model, and introduces its length-controlled win rate.
---

## What it shows

- Describes AlpacaEval as an LLM-based automated evaluation on a fixed set of 805 instructions chosen to be representative of user interactions on the Alpaca web demo; for each instruction a baseline model and the evaluated model produce responses, a GPT-4 turbo-based evaluator compares them and gives the probability that it prefers the evaluated model, and the win rate is the expected value of that probability over the instructions (Section 2, "AlpacaEval", and "Setup").
- Introduces AlpacaEval-LC, which fits a logistic regression to the auto-annotator's preferences with terms for the model, the normalized difference in response lengths and the instruction difficulty, and defines the length-controlled win rate by predicting the preference with the length term set to zero (Section 3, Equations 1 and 2).
- Reports that length control reduces the sensitivity of the metric to prompting for verbosity: the win rate of the baseline model `gpt4_1106_preview` moves between 22.9% and 64.3% under three verbosity prompts with the raw metric and between 41.9% and 51.6% with the length-controlled metric, and the normalized standard deviation across the prompts falls from 25% to 10% (Section 4.1).
- Reports that the length-controlled win rate raises the Spearman correlation with Chatbot Arena from 0.94 to 0.98, computed over the 38 models evaluated on both benchmarks (Section 4.2).
- Reports that truncating the outputs of GPT-4 raises the win rate from 3.7 under AlpacaEval 2.0 to 25.9 under the length-controlled metric without regularization, and that the weak regularization on the length coefficient decreases this gamed win rate to 12.2 (Section 4.3).

## Limits

The paper states that it tests the debiasing only on AlpacaEval, which uses a set of relatively simple English instructions and one particular prompt for the LLM judge, that length control assumes one wants to compare model and baseline as if their outputs had the same length, and that it does not solve the other issues of an LLM judge (Section 5, "Limitations"). It also reports that LLM judges show some preference for their own outputs, although the ranking of the models it compared did not change with the judge (Section 5, Table 2).
