---
type: definition
kind: object
family: benchmark
aliases: [Automated Programming Progress Standard]
summary: "A benchmark of 10,000 Python programming problems posed in natural language, scored by running the generated program on test cases written for the problem."
source: "[[hendrycks2021measuring]]"
locator: "Section 3"
measures: "How well a model writes Python code that meets a specification given in natural language, judged by running the generated program on the problem's test cases rather than by similarity to a reference solution."
domain: [code, reasoning]
metric: "Two metrics: the test case average, the mean over problems of the fraction of a problem's test cases that the generated program passes, and strict accuracy, the fraction of problems whose generated program passes every test case."
items: 10000
review: draft
---

**APPS** (the Automated Programming Progress Standard) is a benchmark of 10,000 Python programming problems collected from open-access coding websites, such as Codeforces, Kattis, Codewars and AtCoder, and posed as specifications in unrestricted natural language, with 131,777 test cases and 232,421 ground-truth solutions written by humans. The problems are split evenly into 5,000 training and 5,000 test problems; the average problem is 293.2 words long, and a problem in the test set has 21.2 test cases on average. Each problem is of one of three difficulty levels, introductory, interview or competition, and in one of two formats: call-based, where the starter code is usually a function header and the answer is the function's return value, or standard input, where the program reads standard input and prints its answer. A generated program is scored by running it on the problem's test cases: the test case average is the mean over problems of the fraction of test cases passed, and strict accuracy is the fraction of problems for which every test case passes.

```quote
The APPS dataset consists of problems collected from different open-access coding websites such as Codeforces, Kattis, and more. [...] The Automated Programming Progress Standard, abbreviated APPS, consists of $10,\!000$ coding problems in total, with $131,\!777$ test cases for checking solutions and $232,\!421$ ground-truth solutions written by humans.
```

## Remarks

- The three difficulty levels hold 3,639 introductory problems, of which 1,000 are in the test set, 5,000 interview problems, of which 3,000 are in the test set, and 1,361 competition problems, of which 1,000 are in the test set ([[hendrycks2021measuring]], Section 3).
- The dataset is licensed under CC BY-SA 3.0, in accordance with the licences of the problems it takes from Kattis, and the code of the evaluation framework under the MIT licence ([[hendrycks2021measuring]], Appendix A).
- The source warns that some problems, mainly from Kattis, have only two test cases, so that a model that guesses both correctly is scored as passing: of the 12 problems with two test cases that GPT-Neo 2.7B passed, 8 were false positives, and of the 6 problems with three test cases that it passed, 1 was a false positive ([[hendrycks2021measuring]], Section 3).
