---
type: definition
kind: object
family: benchmark
aliases: ["Mostly Basic Programming Problems"]
summary: "974 short Python programming problems, each with a short description, a reference function and three test cases, used to measure program synthesis from natural language."
source: "[[austin2021program]]"
locator: "Section 2.1"
measures: "Whether a language model can write a short Python function that solves a problem stated in natural language, checked by executing the function against the problem's test cases."
domain: code
metric: "Functional correctness: the fraction of sampled programs that pass the test cases, and the fraction of problems solved by any sample."
items: 974
review: draft
---

**Mostly Basic Programming Problems** (**MBPP**) is a benchmark of 974 short Python programs. Each problem, written by a crowdworker, consists of a short problem statement, a single self-contained function that solves it, three test cases that check the function's semantic correctness, and a reference solution that passes all three ([[austin2021program]], Section 2.1). The problems are designed to be solvable by entry-level programmers, and they range from simple numeric manipulations to tasks that need standard-library functions or external knowledge such as the definition of an integer sequence. The authors inspected, edited and pruned a subset of the questions, requiring a standard function signature, an unambiguous description and test cases that reflect it, and the 426 questions that remain are called the edited dataset ([[austin2021program]], Section 2.1). A model's answer is scored by executing the sampled function against the test cases, and the paper reports both the fraction of problems that any of 80 samples solves and the fraction of samples that solve their problem ([[austin2021program]], Sections 3 and 4.1).

```quote
The Mostly Basic Programming Problems dataset contains $974$ short Python programs constructed by crowd-sourcing to an internal pool of crowdworkers who have basic knowledge of Python.
We asked crowd-sourcing participants to write a short problem statement, a single self-contained Python function solving the problem specified, and three test cases that check for semantic correctness of the function.
Participants also provided a ground-truth solution that passes all three test cases.
```

## Remarks

- The 974 problems are split in the paper's experiments into 10 held out for few-shot prompting, 500 for testing, 374 for fine-tuning and the rest for validation; the entry's `items` counts the whole dataset ([[austin2021program]], Section 2.1).
- The test cases do not fully determine the semantics of every problem: the paper estimates that about 12% of the solutions it counts would fail adversarially written tests ([[austin2021program]], Section 4.4).
