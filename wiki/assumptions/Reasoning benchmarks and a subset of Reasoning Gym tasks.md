---
type: assumption
summary: "ProRL is evaluated on mathematics, coding, STEM and instruction-following benchmarks and on 18 of 96 randomly selected Reasoning Gym tasks."
axis: data
source: "[[liu2025prolonged]]"
locator: "Section 3.4 and Section 4"
review: draft
---

ProRL is evaluated on mathematics benchmarks AIME2024, AIME2025, AMC, MATH, Minerva Math and Olympiad Bench; coding benchmarks from PRIME including APPS, Codecontests, Codeforces and TACO, plus HumanEvalPlus and LiveCodeBench; 100 samples from each Reasoning Gym task; and a curated subset of GPQA Diamond and IFEval for STEM reasoning and instruction following. In the Section 4 analysis it randomly selects 18 of the 96 Reasoning Gym tasks and re-runs the other math, code, STEM and instruction-following benchmarks.

```quote
Evaluation Benchmarks. We evaluate models on the breadth of various tasks across math, coding, reasoning, and instruction following. For math, we follow DeepScaleR [3] and SimpleRL [21], and evaluate on AIME2024 [22], AIME2025 [23], AMC [24] (composed of AMC2022 and AMC2023), MATH [25], Minerva Math [26], and Olympiad Bench [27]. [...] We also include benchmarks HumanevalPlus [32] and LiveCodeBench [33]. For logic puzzles, we reserved 100 samples from each reasoning gym tasks as test datasets for evaluation. [...] from GPQA Diamond [34] and IFEval [35] to evaluate the capability of our models in STEM reasoning and instruction following [36]. [...] To evaluate whether prolonged ProRL training enhances reasoning beyond the base model, we increase inference samples to 256 and re-evaluate performance. Due to compute limits, we randomly select 18 Reasoning Gym tasks (out of 96) and re-run all other benchmarks: math, code, STEM reasoning, and instruction following.
```

## Remarks

- The paper's evaluation suite is named in Section 3.4 and the 256-sample Section 4 analysis uses the selected subset of Reasoning Gym tasks and the other benchmarks ([[liu2025prolonged]], Sections 3.4 and 4).
