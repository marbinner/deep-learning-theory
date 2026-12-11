---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 164 hand-written Python problems, each a function signature, a docstring and a body, whose completion is scored by the unit tests it passes."
source: "[[chen2021evaluating]]"
locator: "Sections 2.1, 2.2, 3.3 and 3.4, and the Abstract"
measures: "The functional correctness of code synthesised from a docstring: whether a completion of the problem passes the unit tests the problem carries."
domain: code
metric: "pass@ $k$: the fraction of problems solved when any of $k$ completions passes the unit tests; with $N \\geq k$ samples drawn per problem and $c$ of them passing, the unbiased estimator $1 - \\binom{N-c}{k}/\\binom{N}{k}$ averaged over the problems, and the paper draws $N = 200$ with $k \\leq 100$."
items: 164
review: draft
---

**HumanEval** is an evaluation set of 164 hand-written Python programming problems, released with the Codex report ([[chen2021evaluating]], Section 2.2). Each problem consists of a function signature, a docstring, a body and several unit tests, 7.7 on average; the tasks assess language comprehension, reasoning, algorithms and simple mathematics ([[chen2021evaluating]], Section 2.2). The report scores a model on it by pass@$k$, the fraction of problems solved when any of $k$ completions passes the unit tests: with $N \geq k$ samples drawn per problem and $c$ of them passing, it calculates the unbiased estimator

$$\operatorname{pass@}k := \mathbb{E}\left[1 - \frac{\binom{N-c}{k}}{\binom{N}{k}}\right],$$

whose expectation is over the problems, and draws $N = 200$ with $k \leq 100$ ([[chen2021evaluating]], Section 2.1, Eq. (1)). On the set, Codex solves 28.8% of the problems at one sample per problem and 70.2% at 100 samples per problem ([[chen2021evaluating]], Abstract); Table 1 of the report gives Codex-12B pass@1 28.81% and pass@100 72.31% ([[chen2021evaluating]], Section 3.4).

> [!notation]
> - $N$ — the number of samples drawn for one problem. The source writes `n`; the wiki's $n$ is the number of training examples.
> - $c$ — the number of those samples that pass the unit tests of the problem.

```quote
We evaluate functional correctness on a set of 164 hand-written programming problems, which we call the HumanEval dataset. Each problem includes a function signature, docstring, body, and several unit tests, with an average of 7.7 tests per problem. It is important for these tasks to be hand-written, since our models are trained on a large fraction of GitHub, which already contains solutions to problems from a variety of sources. [...] Programming tasks in the HumanEval dataset assess language comprehension, reasoning, algorithms, and simple mathematics.
```

## Remarks

- The paper chose functional correctness over match-based scores such as BLEU: match-based metrics cannot account for the space of programs that are functionally equivalent to a reference solution, and functional correctness is what a developer judges a program by (Section 2.1).
- The estimator in Eq. (1) is unbiased for the probability that at least one of $k$ samples passes; estimating it with $1 - (1-\hat{p})^{k}$ from the empirical pass@1 is biased (Section 2.1 and Appendix A).
- The paper reports no confidence interval on the pass rates it measures on these 164 problems, and reports the novelty of the problems only as their having been hand-written and not programmatically copied from existing sources (Section 2.2, Figure 2).
