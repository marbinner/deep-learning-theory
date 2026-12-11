---
type: definition
kind: object
family: benchmark
summary: "A dataset of 8,500 grade-school mathematics word problems written by human problem writers, each taking two to eight steps to solve, with a natural-language solution that primarily involves elementary arithmetic."
source: "[[cobbe2021training]]"
locator: "Section 2"
measures: "Whether a model can solve multi-step grade-school mathematics word problems stated in natural language; the paper presents the dataset as a probe of the informal reasoning ability of large language models."
domain: [mathematics, reasoning]
metric: "The fraction of test problems whose final answer is correct."
items: 8500
review: draft
---

**GSM8K** is a dataset of 8,500 grade-school mathematics word problems written by human problem writers, split into 7,500 training problems and 1,000 test problems ([[cobbe2021training]], Section 2). Each problem takes between 2 and 8 steps to solve, and its solution primarily involves a sequence of elementary calculations with the basic arithmetic operations $+$, $-$, $\times$ and $\div$ that reaches a final answer; the solutions are written in natural language rather than as equations ([[cobbe2021training]], Section 2). The paper presents the dataset as a probe of the informal reasoning ability of large language models ([[cobbe2021training]], Section 1), and it judges a solution by whether its final answer is correct, so that a model's score is the fraction of test problems it solves ([[cobbe2021training]], Sections 4 and 4.2). The full dataset is released at https://github.com/openai/grade-school-math ([[cobbe2021training]], Section 2).

```quote
GSM8K consists of 8.5K high quality grade school math problems created by human problem writers. We segmented these into 7.5K training problems and 1K test problems. These problems take between 2 and 8 steps to solve, and solutions primarily involve performing a sequence of elementary calculations using basic arithmetic operations ($+-\times\div$) to reach the final answer. A bright middle school student should be able to solve every problem.
```

## Remarks

- The paper writes the size as 8.5K problems, 7.5K for training and 1K for testing (Section 2); the entry's `items` is the 8,500 problems in all, of which the 1,000 test problems are the ones a model is scored on.
- The problems were written by contractors, first a starting set of a thousand collected on Upwork and the rest through Surge AI; workers re-solved every problem, and the paper estimates that 1.7% of problems still produce disagreements among contractors (Appendix A).
- The paper injects calculation annotations into the training solutions and trains its models to use them as a calculator at test time (Section 4, Appendix C).
