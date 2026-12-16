---
type: assumption
summary: "The MATH training set is filtered to problems solved by the final policy and partitioned by accuracy into disjoint difficulty subsets."
axis: data
source: "[[nguyen2026primacy]]"
locator: "Section 6.1 and Appendix B"
review: draft
---

The source fine-tunes on the MATH training dataset, discards problems with zero accuracy under the final policy, and partitions the remaining solvable problems into disjoint subsets of increasing difficulty by their pass@1 accuracy. Separate policies are trained on each subset and evaluated on OlympiadBench, Minerva and MATH-500 (Section 6.1 and Appendix B).

```quote
Setup. We fine-tune the Qwen2.5-3B-Instruct model on the MATH dataset and filter out unsolved problems under the final policy to focus on solvable instances. The remaining data is partitioned into disjoint subsets of increasing difficulty based on pass@1 accuracy, and separate policies are trained on each subset to analyze how learning dynamics vary with difficulty level.
```

## Remarks

- The difficulty of an example is measured by the model's accuracy rather than directly manipulated; the source says the full experimental details are in Appendix B (Section 6.1 remark).
