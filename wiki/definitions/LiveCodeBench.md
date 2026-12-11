---
type: definition
kind: object
family: benchmark
summary: "A benchmark of competitive-programming problems collected over time from weekly contests on LeetCode, AtCoder and CodeForces, scored by pass@1 over four scenarios; a model is evaluated only on problems released after its training cutoff."
source: "[[jain2024livecodebench]]"
locator: "Abstract, Sections 1-4 and Table 1"
measures: "A model's code capabilities beyond text-to-code generation: it also measures self-repair, code execution and test output prediction, and scores a model only on problems released after its training cutoff, so that the score estimates performance on problems the model has not seen."
domain: code
metric: "pass@1: of 10 candidate answers per problem, the fraction that are correct; in code generation and self-repair a program is correct only if it passes all of the problem's tests (about 17 on average)."
items: 511
review: draft
---

**LiveCodeBench** is a benchmark that evaluates large language models on code, built to avoid the contamination of earlier benchmarks: it collects new problems over time from weekly contests on LeetCode, AtCoder and CodeForces, tags each with its release date, and evaluates a model only on the problems released after the model's cutoff date ([[jain2024livecodebench]], Sections 1 and 3.1). The paper evaluates four scenarios: code generation from a natural-language problem statement, self-repair of an incorrect program given error feedback, code execution (predicting the output of a given program on a given input), and test output prediction (predicting the expected output of a problem on a given test input); in each, the answer is scored with pass@1, of 10 candidate answers per problem, and in code generation and self-repair a program counts as correct only if it passes all of the problem's tests ([[jain2024livecodebench]], Sections 2 and 4). At the end of May 2024 the benchmark hosted 511 problems, released between May 2023 and May 2024 and split into 182 Easy, 206 Medium and 123 Hard, with about 17 tests per problem on average, drawn from 267 AtCoder problems, 235 LeetCode problems and 9 CodeForces problems ([[jain2024livecodebench]], Table 1).

```quote
In this work, we propose LiveCodeBench, a comprehensive and contamination-free evaluation of LLMs for code, which [...] collects new problems over time from contests across three competition platforms, namely LeetCode, AtCoder, and CodeForces. Notably, our benchmark also focuses on a broader range of code-related capabilities, such as self-repair, code execution, and test output prediction, beyond just code generation. Currently, LiveCodeBench hosts over five hundred coding problems that were published between May 2023 and May 2024. We have evaluated $18$ base LLMs and $34$ instruction-tuned LLMs on LiveCodeBench.
```

## Remarks

- The benchmark is live: it keeps adding problems, so its size grows over time (Section 8); Table 1 reports the problems collected from May 2023 to May 2024, 511 of them.
- The paper's evaluations use only the problems released since September 2023 (349 problems), to avoid the contamination of the DeepSeek models, which it estimates adds 1--1.5% performance variation to the code generation scores ([[jain2024livecodebench]], Sections 5.2 and 7).- The benchmark focuses on Python and on competition-programming problems, and the paper recommends it as a starting point for evaluation and further domain-specific evaluations alongside ([[jain2024livecodebench]], Section 7).
