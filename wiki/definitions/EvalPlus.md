---
type: definition
kind: object
family: benchmark
summary: "An evaluation framework that augments a code-generation benchmark with automatically generated test cases, used to build HumanEval+, which extends HumanEval's tests by 80 times."
source: "[[liu2023code]]"
locator: "Abstract, Sections 2.1-2.3 and 3"
measures: "The functional correctness of language-model-generated code: whether a program matches the ground-truth implementation on a large set of automatically generated test inputs, beyond the few tests that a benchmark ships."
domain: code
metric: "pass@ $k$ on the augmented tests: the fraction of problems solved when any of $k$ sampled programs passes every test, with a program counted correct only if it matches the ground-truth output on each input; the paper draws 200 samples per problem at temperatures 0.2, 0.4, 0.6 and 0.8 and also evaluates greedy decoding, comparing exactly, and for floating-point outputs within the absolute difference annotated in HumanEval or $10^{-6}$ where none is annotated."
items: 164
review: draft
---

**EvalPlus** is an evaluation framework for code synthesis that augments a benchmark's test cases with a much larger set generated automatically, so that a generated program is counted correct only where it agrees with the ground-truth implementation on every one of those inputs ([[liu2023code]], Abstract). It first asks ChatGPT for seed inputs, giving it the ground-truth solution, a sample of the existing test inputs and an instruction to produce corner cases; it then mutates those seeds by type, incrementing and decrementing numbers, removing, repeating or replacing the elements and sub-strings of lists, tuples, sets and strings, and removing, updating or inserting the key-value pairs of dictionaries; and it filters out inputs that violate the function's preconditions, which 83 of the 164 problems annotate as code assertions (Sections 2.1 and 2.3, Table 1). The oracle is differential testing, the comparison of the candidate program's output with the ground truth's on each input (Section 2.1). Applied to [[HumanEval]], EvalPlus multiplies its tests by 80 to give HumanEval+, 164 problems with 764.1 tests each on average against 9.6, and it re-implements and tests every ground truth (Abstract, Section 3, Table 2). An optional greedy set-cover reduction keeps a subset of the tests that preserves branch coverage, killed mutants and the wrong samples of other models, giving HumanEval+-mini with 16.1 tests per problem, 47 times smaller than HumanEval+ (Sections 2.2 and 3, Table 2).

```quote
To answer this, we propose EvalPlus – a code synthesis evaluation framework to rigorously benchmark the functional correctness of LLM-synthesized code. EvalPlus augments a given evaluation dataset with large amounts of test-cases newly produced by an automatic test input generator, powered by both LLM- and mutation-based strategies. While EvalPlus is general, we extend the test-cases of the popular HumanEval benchmark by $80\times$ to build HumanEval+.
```

## Remarks

- The paper applies EvalPlus to HumanEval alone, which has 164 problems; Section 5 names applying it to other code benchmarks such as [[MBPP]] as future work.
- The paper finds 18 defects in HumanEval's ground truths, 11% of the problems: five unhandled edge cases, ten incorrect implementations and three performance problems (Section 3).
- HumanEval+-mini is reduced over branch coverage, mutant killing and LLM sample killing together, and it is validated by leave-one-out cross validation, so for each evaluated model the suite is built without its own sample kills (Section 3, Table 4).
- A solution is counted wrong if it takes longer than the larger of four times the ground truth's run time on a test and 200 milliseconds (Appendix A).
