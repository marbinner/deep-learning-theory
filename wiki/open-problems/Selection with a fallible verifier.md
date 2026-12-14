---
type: open-problem
summary: "At what search budget does increasing the number of candidates reduce accuracy because the verifier systematically favors a class of wrong answers?"
home: "[[Open problems]]"
prerequisites: ["[[Test-time compute scaling]]", "[[Reward hacking]]"]
status: open
review: draft
---

> [!open]
> Given a small set of scored and checked answers, can we predict the first budget at which drawing one more candidate lowers the probability that the highest-scoring answer is correct?

## The question

Fix a problem, generator, sampling rule, verifier and rule for ties. Draw candidates independently. Use a separate correctness check to evaluate the answer returned by the verifier.

![[Best-of-N sampling]]

Compare the probability of returning a correct answer at two consecutive budgets. The target is the first strict drop within a specified range, or a certificate that there is none. A flat stretch does not count as a drop. The probability averages over fresh draws and tie breaking for the *same* problem. An average over a benchmark is a second target and needs its own prediction.

This is one formulation of the question. The papers below study related quantities and do not state this finite-budget prediction task as a conjecture.

```figure
id: verifier-choice-vs-coverage
title: A correct answer can lose its place
about: A schematic of best-of-N sampling. The boxes give invented verifier scores, ordered from low to high. The first two candidates already include a correct answer. A third candidate wins on score while failing the separate correctness check.
frame: 0 .. 15 | 0 .. 6.5
text: (2.65,4.75) | Two candidates
text: (2.65,1.45) | Three candidates
box: (5,4.1) (7.7,5.4) | 0.2 wrong | grey
box: (8.2,4.1) (10.9,5.4) | 0.7 right | second
text: (9.55,3.65) | selected | second
box: (5,0.8) (7.7,2.1) | 0.2 wrong | grey
box: (8.2,0.8) (10.9,2.1) | 0.7 right | second
box: (11.4,0.8) (14.1,2.1) | 0.9 wrong | third
text: (12.75,0.35) | selected | third
```

## What is known

There are two distinct observations to explain. A selector can stop improving while the set of candidates keeps improving.

![[Selection methods plateau while coverage keeps rising]]

Accuracy can also fall over part of the measured range.

![[Best-of-N accuracy can fall as coverage rises on math problems]]

A related experiment measures the score assigned by a second model. Its outcome is a reward, whereas the question here asks about a binary correctness check.

![[Reward model overoptimization lowers the gold reward]]

## What a solution would have to show

Specify which score distributions and sampling rules the prediction covers. Estimate the first drop from a stated number of checked candidates, with an uncertainty interval and a probability of error. Allow an inconclusive answer when the data do not resolve the sign. Report how often the method is conclusive.

A useful test would reserve independent pools for evaluation, compare consecutive budgets on the same draws, and report false alarms on curves that only flatten. A lower bound could instead exhibit two score distributions that a pilot rarely distinguishes but that give very different first drops.

## Approaches tried

- **Resample a large pool.** [[brown2024large]] (Section 4.1) compares selection rules on subsets of existing answers. This measures the gap to [[Coverage of repeated sampling|coverage]] over the sampled budgets. Predicting outside that pool requires information about answers the pool missed.
- **Compare extreme scores.** [[yano2026tail]] (Sections 3 and 5) models the highest scores of correct and incorrect candidates separately and proposes a stopping rule from a fitted mixture. A limit at large budgets leaves the first change between neighboring budgets undetermined. Estimating which component represents correct answers is itself a source of error (Appendix B.1).
- **Track an independent evaluator.** [[gao2023scaling]] (Section 3.2) varies optimization against a proxy while monitoring a separate reward. Transferring that comparison to pass-fail tasks requires specifying how a reward change affects correctness.
