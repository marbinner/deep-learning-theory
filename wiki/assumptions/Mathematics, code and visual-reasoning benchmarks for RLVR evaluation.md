---
type: assumption
summary: "Evaluation uses mathematics, code and visual-reasoning benchmarks with exact-answer or unit-test checks."
axis: data
source: "[[yue2025does]]"
locator: "Sections 3.1–3.3"
review: draft
---

Evaluation uses competition mathematics benchmarks (GSM8K, MATH500, Minerva, Olympiad, AIME24 and AMC23), code-generation benchmarks (LiveCodeBench v5, HumanEval+ and MBPP+) and visual-reasoning benchmarks (filtered MathVista-TestMini and MathVision-TestMini after training on Geometry3K). The condition fixes the benchmark families compared in the source; the model and sampling procedure are separate conditions.

```quote
We compare the pass@$k$ curves of base and zero-RL models on benchmarks of varying difficulty:
GSM8K Cobbe et al. (2021), MATH500 Hendrycks et al. (2021), Minerva Lewkowycz et al. (2022), Olympiad He et al. (2024), AIME24, and AMC23.
[...]
For evaluation, models are assessed on LiveCodeBench v5, comprising 279 problems that span from August 2024 to January 2025 Jain et al. (2025),
as well as HumanEval+ and MBPP+ Liu et al. (2023).
[...]
We use the EasyR1 framework Zheng et al. (2025) to train Qwen2.5-VL-7B Bai et al. (2025) on Geometry3K Lu et al. (2021), and evaluate its visual reasoning capabilities on filtered MathVista-TestMini Lu et al. (2024) and MathVision-TestMini Wang et al. (2024), where multiple-choice questions are removed.
```

## Remarks

- This condition describes the evaluation sets of the source's comparison; it does not say that the model was trained on them.
