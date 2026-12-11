---
type: definition
kind: object
family: benchmark
aliases: [Mathematics Aptitude Test of Heuristics]
summary: "A benchmark of 12,500 competition mathematics problems, 7,500 for training and 5,000 for test, each with a step-by-step solution and a final boxed answer scored by exact match."
source: "[[hendrycks2021measuring]]"
locator: "Section 3.1"
measures: "How well a model solves competition mathematics problems by generating the final answer to a problem, which the paper presents as a measure of problem-solving ability rather than of plug-and-chug calculation."
domain: mathematics
metric: "Accuracy: the fraction of test problems whose answer, parsed from the content of the model's box delimiter, is equivalent to the ground truth under the dataset's formatting rules for fractions, parentheses, units, spacing and numbers."
items: 12500
review: draft
---

**MATH** (the Mathematics Aptitude Test of Heuristics) is a benchmark of 12,500 competition mathematics problems, 7,500 for training and 5,000 for test, each with a step-by-step solution and a final boxed answer ([[hendrycks2021measuring]], Section 3.1). The problems are drawn from mathematics competitions including the AMC 10, AMC 12 and AIME, span seven subjects — Prealgebra, Algebra, Number Theory, Counting and Probability, Geometry, Intermediate Algebra and Precalculus — and carry a difficulty level from 1 to 5, assigned after AoPS so that a subject's easiest problems for humans are level 1 and its hardest are level 5. Problems and solutions are written in LaTeX and figures are encoded in the Asymptote language, so that a text-only model can be given a diagram. A model answers by generating the final answer, and an answer is correct when the content of its `\boxed{}` command is equivalent to the ground truth after the dataset's formatting rules are applied, which make equivalent encodings of fractions, parentheses, units, spacing and numbers count as the same answer; accuracy on the test problems is the metric.

```quote
The MATH dataset consists of problems from mathematics competitions including the AMC 10, AMC 12, AIME, and more. [...] The Mathematics Aptitude Test of Heuristics dataset, abbreviated MATH, has $12,\!500$ problems ($7,\!500$ training and $5,\!000$ test). With this many training problems, models can learn many useful heuristics for problem solving. Each problem has a step-by-step solution and a final boxed answer.
```

## Remarks

- `items` counts the whole dataset, as the source states it: 12,500 problems. The benchmark is scored on its 5,000 test problems, and the 7,500 training problems are the part a model is trained on.
- The paper calls MATH both a dataset and a benchmark, and introduces beside it AMPS, a separate auxiliary pretraining corpus of Khan Academy and Mathematica problems that is not part of the benchmark ([[hendrycks2021measuring]], Sections 3.1 and 3.2).
- The paper reports that a computer science PhD student who does not especially like mathematics scored about 40% on 20 sampled test problems and a three-time IMO gold medallist 90% ([[hendrycks2021measuring]], Section 3.1).
