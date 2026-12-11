---
type: definition
kind: object
summary: A teacher-student setup in which the teacher and the student are each a one-layer network of the same size, the teacher producing the labels and the student learning them.
axis: architecture
source: "[[saglietti2022analytical]]"
locator: "Section 2"
models: ["[[Teacher-student setup]]"]
review: draft
---

A **one-layer teacher-student model** is a [[Teacher-student setup (definition)|teacher-student setup]] in which the teacher and the student are each a one-layer network of the same size. The teacher produces the labels, and the student is trained on them.

```quote
The model entails a simple teacher-student setup, where teacher and student are each shallow 1-layer neural networks of size $N$ (also known as perceptrons).
```

## Remarks

- The source uses a student with a sigmoidal activation, written `σ` in the paper, in its online analysis (Section 3); the statement of the online result names that activation. This definition fixes only that both networks have one layer and the same size.
- The teacher's sparsity is a separate condition, [[Sparse teacher]]; the distribution of the inputs is [[Difficulty-dependent irrelevant input variance]].
