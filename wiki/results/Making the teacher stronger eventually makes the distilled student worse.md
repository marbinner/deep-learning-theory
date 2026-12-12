---
type: result
summary: "In the paper's transformer distillation runs on C4, as the teacher's size and cross-entropy improve, the student's cross-entropy first falls and then rises: there is a capacity gap and an optimal teacher."
rigor: empirical
provenance: published
source: "[[busbridge2025distillationlaws]]"
locator: "Section 4.2 (Figure 4), Section 4.3, Appendix C"
assumes: ["[[C4]]", "[[Next-token prediction on text]]", "[[Knowledge distillation (definition)]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Distillation scaling laws]]"]
review: draft
---

In the paper's transformer distillation runs on the English subset of C4, with teachers at a tokens-per-parameter ratio of about 20 and students of two sizes at several student ratios, the student's cross-entropy decreases as the teacher's size grows, reaches an optimum, and then increases: making the teacher stronger eventually makes the distilled student worse. The paper calls this the capacity gap and reads it as a gap in the learning capacities of the teacher and the student, both in their hypothesis spaces and in their ability to optimize, of which a gap in size is a special case.

```quote
In Figure 4, we observe the capacity gap, where improving teacher performance does not always improve student performance, and even reduces student performance eventually. [...] Our parameterization resolves outstanding questions about the capacity gap, showing that it is a gap in learning capacity (both hypothesis space and ability to optimize) between the teacher and student, and not only about their relative sizes, which is a special case.
```

## Method

The runs of Figure 4 distill students of two sizes, trained at token-to-parameter ratios from 20 to 320, from ten teachers of various sizes all at a token-to-parameter ratio of about 20. The models, data and objective are those of [[The distilled student's cross-entropy follows a fitted law in the teacher's loss and the student's size|the distillation scaling law]]. The same U-shape appears in a controlled setting of the paper's Appendix C.2: two-hidden-layer ReLU MLPs trained on a synthetic mapping problem, where the student's cross-entropy and accuracy both improve as the teacher's hidden width grows and then worsen past a point (for the width-256 student), and once a large teacher is trained on more data.

## Remarks

- The paper's own explanation in the kernel-regression setting of its Appendix C.1 is a proof, recorded on this wiki as [[A stronger teacher raises the student's error once its capacity exceeds the student's]].
- The Kullback-Leibler divergence between teacher and student is reported to increase with the teacher's capability in all cases (the paper's Section E.3), which the paper reads as the student finding the stronger teacher harder to model.
