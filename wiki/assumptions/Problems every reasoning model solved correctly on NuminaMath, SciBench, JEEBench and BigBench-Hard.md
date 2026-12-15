---
type: assumption
summary: The problems are those every evaluated reasoning model solved correctly — 600 NuminaMath-olympiad, 231 SciBench/JEEBench and 326 BigBench-Hard problems — so errors after an intervention arise from the intervention, not the problem.
axis: data
source: "[[vonrecum2026robust]]"
locator: "Section 3.2"
review: draft
---

The inputs are the problems of three domains, restricted to those every evaluated model solved correctly before any intervention: 600 Math problems from the olympiads subset of NuminaMath with numerically parsable answers (downsampled to at most 20 problems per unique answer), 231 Science problems from SciBench and JEEBench, and 326 Logic problems from five challenging BigBench-Hard subsets — Causal Judgement, Dyck Languages, Logical Deduction with 7 Objects, Tracking 7 Shuffled Objects and Formal Fallacies. The restriction is what attributes an error after an intervention to the intervention: the source tests robustness only on problems within the models' capabilities, so a continuation that gets the answer wrong is evidence against the model's recovery, not evidence about the problem.

```quote
Next, we generate answers with all evaluated models, using each model’s recommended hyperparameters (Section D.6). From these, we select 600 problems that all models solved correctly. This ensures that robustness is tested only on problems within the models’ capabilities, so that observed errors arise only from interventions.
[...]
For Science, we use SciBench (Wang et al., 2024a) and JEEBench (Arora et al., 2023). For Logic, we use challenging BigBench-Hard subsets (Suzgun et al., 2023), including Causal Judgement, Dyck Languages, Logical Deduction with 7 Objects, Tracking 7 Shuffled Objects, and Formal Fallacies. In both cases, we keep only the intersection of problems solved correctly by all models, yielding 231 Science and 326 Logic problems.
```

## Remarks

- The condition says what the problems are, not how the chains are generated or decoded; [[Reasoning models recover from interventions on their chain of thought]] samples its eight continuations at temperature 0.6 and top-p 0.95, which is not the condition of [[Greedy decoding of the generated chain]].
- It is unlike [[Chains of thought generated on math and logic benchmarks]] in both the benchmarks and the filtering: the firke2026cascade benchmarks are MATH Level 4–5, GSM8K, BBH logical deduction and AIME 2026 with no cross-model correctness filter, while the vonrecum2026robust benchmarks are those above and every problem was solved correctly by all nine models.
- [[Reasoning models recover from interventions on their chain of thought]] holds under it.