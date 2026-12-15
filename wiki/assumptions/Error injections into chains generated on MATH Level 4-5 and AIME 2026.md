---
type: assumption
summary: The error injections are run on chains generated on MATH Level 4–5, the source's primary injection benchmark, and on AIME 2026, a frontier-only contamination check on problems post-dating the models' training cutoffs.
axis: data
source: "[[firke2026cascade]]"
locator: "Section 4, Appendix K C2"
implies: ["[[Chains of thought generated on math and logic benchmarks]]"]
review: draft
---

The chains the single arithmetic-operand error is injected into are generated on two benchmarks of mathematical reasoning. The primary injection run uses MATH Level 4–5, the source stating that these problems are plausibly in the models' training data and that memorization is a potential mechanism for the high survival rates. The only other benchmark the injection experiment uses is AIME 2026, competition-level problems post-dating all model training cutoffs, run as a contamination check on the two frontier models alone; the local models are excluded there for producing too few correct chains (at most 3) for injection. No injection result of the source uses GSM8K or BBH logical deduction: those benchmarks belong to the observational self-excitation study ([[The self-excitation ratio of step errors in a chain of thought]]), whose chains are generated on them.

```quote
Our primary injection experiments use MATH problems that are plausibly in the models’ training data, making memorization a potential mechanism for high survival rates.
[...]
Table 11: AIME 2026 injection results (frontier models only). Local models are excluded as they produce too few correct chains (${\leq}3$) for injection.
```

## Remarks

- The condition is narrower than [[Chains of thought generated on math and logic benchmarks]] on the same part of the setup: every setup meeting this one meets that one, and the injection result cites this note instead.
- It says nothing about how the chains are decoded; [[Greedy decoding of the generated chain]] names the decoding the injection run uses.
- [[One injected token error leaves most chains correct]] holds under it.