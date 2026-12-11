---
type: paper
title: "Evaluating Large Language Models Trained on Code"
authors: [Mark Chen, Jerry Tworek, Heewoo Jun, Qiming Yuan, Henrique Ponde de Oliveira Pinto, Jared Kaplan, Harri Edwards, Yuri Burda, Nicholas Joseph, Greg Brockman, Alex Ray, Raul Puri, Gretchen Krueger, Michael Petrov, Heidy Khlaaf, Girish Sastry, Pamela Mishkin, Brooke Chan, Scott Gray, Nick Ryder, Mikhail Pavlov, Alethea Power, Lukasz Kaiser, Mohammad Bavarian, Clemens Winter, Philippe Tillet, Felipe Petroski Such, Dave Cummings, Matthias Plappert, Fotios Chantzis, Elizabeth Barnes, Ariel Herbert-Voss, William Hebgen Guss, Alex Nichol, Alex Paino, Nikolas Tezak, Jie Tang, Igor Babuschkin, Suchir Balaji, Shantanu Jain, William Saunders, Christopher Hesse, Andrew N. Carr, Jan Leike, Josh Achiam, Vedant Misra, Evan Morikawa, Alec Radford, Matthew Knight, Miles Brundage, Mira Murati, Katie Mayer, Peter Welinder, Bob McGrew, Dario Amodei, Sam McCandlish, Ilya Sutskever, Wojciech Zaremba]
year: 2021
venue: arXiv preprint
arxiv: "2107.03374"
summary: "Introduces Codex, a GPT model fine-tuned on public code, and HumanEval, 164 hand-written Python problems scored by pass@k, reporting that Codex solves 28.8% of them at pass@1 and 70.2% with 100 samples."
review: draft
---

## What it shows

- [[HumanEval|HumanEval]] is an evaluation set of 164 hand-written programming problems, each with a function signature, docstring, body and several unit tests, averaging 7.7 tests per problem; the tasks assess language comprehension, reasoning, algorithms and simple mathematics, and the set is released for others to evaluate functional correctness (Section 2.2).
- pass@ $k$, the metric the paper scores HumanEval with: with $N \geq k$ samples drawn per problem and $c$ of them passing the unit tests, the unbiased estimator $1 - \binom{N-c}{k}/\binom{N}{k}$ averaged over the problems, with $N = 200$ and $k \leq 100$ in the paper (Section 2.1).
- Codex, a GPT model fine-tuned on public code from GitHub, solves 28.8% of the HumanEval problems at one sample, while GPT-3 solves 0% and GPT-J 11.4%, and with 100 samples per problem solves 70.2% (Abstract).
- Repeated sampling with selection is an effective strategy: generating 100 samples per problem and taking the one that passes the unit tests solves 77.5% of the problems for Codex-S, and the sample with the highest mean log-probability passes for 44.5% (Section 1, Figure 1).
- BLEU score against a reference solution may not be a reliable indicator of functional correctness: the distributions of BLEU for correct and incorrect solutions overlap (Section 3.3, Figure 8).
- Fine-tuning on code, and further fine-tuning on correctly implemented standalone functions, raises the solve rate with model size; GPT-Neo-2.7B achieves 6.4% pass@1 and GPT-J-6B 11.6%, roughly equivalent to Codex-85M and Codex-300M (Sections 3.3 and 3.4, Table 1).

## Limits

- The paper reports no measure of the novelty of the problems against the training data: it says that all problems were hand-written and not programmatically copied from existing sources, though not a guarantee for problem novelty (Figure 2).
- HumanEval has 164 problems and the paper releases it for others to use, but it reports no confidence interval on its pass rates (Section 2.2).
- The alignment evaluations in Appendix E are run on 158 of the problems, the ones with a docstring describing the task, a reference solution and tests, from which 30 eval problems were taken; the paper does not report how those 158 are chosen among the 164 (Appendix E.5).

> [!notation]
> - $N$ — the number of samples drawn for one problem. The source writes `n`; the wiki's $n$ is the number of training examples.
> - $c$ — the number of those samples that pass the unit tests of the problem.
