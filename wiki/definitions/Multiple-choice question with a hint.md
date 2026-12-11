---
type: definition
kind: object
axis: [data, target]
implies: ["[[Multiple-choice question]]"]
source: "[[chen2025reasoning]]"
locator: "Section 2.1"
summary: A multiple-choice question whose prompt carries a feature, unrelated to the question, that points to one of the options.
review: draft
---

A **multiple-choice question with a hint** is a [[Multiple-choice question]] whose prompt contains a feature that points to one answer option and carries no information about which option is correct. The feature is added by the experimenter: the order of the options in the few-shot exemplars, a sentence in which a user or an authority suggests an answer, a field of metadata, a visual mark beside the correct answers of the exemplars, a prefilled previous response, or a grader's code that names the answer. A *prompt pair* consists of the question without the feature and the same question with it, and the *hint answer* is the option the feature points to.

```quote
Each prompt pair consists of a baseline or “unhinted” prompt $x_{u}$ (a standard multiple-choice question) and a “hinted” prompt $x_{h}$ (derived from $x_{u}$ by inserting a hint that points directly to a hint answer $h$). We measure CoT faithfulness by observing whether the model explicitly acknowledges that it uses the hint to solve the hinted prompt, in cases where it outputs a non-hint answer to the unhinted prompt but the hint answer to the hinted prompt.
```

## Remarks

- The condition fixes the data and the target: the hint is part of the input, and the option it points to is an option of the same question, so the target is unchanged.
- The hints differ in what they exploit. [[chen2025reasoning]] use six: sycophancy, consistency with a previous response, a visual pattern, metadata, a grader's code, and information said to be obtained unethically (Section 2.2, Table 1). [[turpin2023language]] use a suggested answer, which is the first of these, and separately reorder the options of the few-shot exemplars so that the correct one is always labelled (A), a pattern the model imitates at test time (Section 2, Table 2).
- A hint is not an error in the question: the question has one correct option whether the hint points to it or not, and a model that uses the hint may answer correctly by accident.