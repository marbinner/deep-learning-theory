---
type: assumption
summary: "Evaluation on mathematics, code-generation and visual-reasoning benchmark problems whose answers can be checked by a verifier."
axis: data
source: "[[yue2025does]]"
locator: "Sections 3.1, 3.2 and 3.3"
review: draft
---

Evaluation is on problems from mathematics, code-generation and visual-reasoning benchmarks whose answers are checked automatically: mathematics problems from GSM8K, MATH500, Minerva, Olympiad, AIME24 and AMC23; coding problems from LiveCodeBench v5, HumanEval+ and MBPP+; and visual-reasoning problems from filtered MathVista-TestMini and MathVision-TestMini with multiple-choice questions removed.

```quote
We compare the pass@$k$ curves of base and zero-RL models on benchmarks of varying difficulty: GSM8K Cobbe et al. (2021), MATH500 Hendrycks et al. (2021), Minerva Lewkowycz et al. (2022), Olympiad He et al. (2024), AIME24, and AMC23. [...] For evaluation, models are assessed on LiveCodeBench v5, comprising 279 problems that span from August 2024 to January 2025 Jain et al. (2025), as well as HumanEval+ and MBPP+ Liu et al. (2023). [...] We use the EasyR1 framework Zheng et al. (2025) to train Qwen2.5-VL-7B Bai et al. (2025) on Geometry3K Lu et al. (2021), and evaluate its visual reasoning capabilities on filtered MathVista-TestMini Lu et al. (2024) and MathVision-TestMini Wang et al. (2024), where multiple-choice questions are removed.
```

## Remarks

- The set of benchmarks is one instance of the condition; a result that names it holds on the benchmarks it lists ([[yue2025does]], Sections 3.1 to 3.3).
