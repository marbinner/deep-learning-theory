---
type: definition
kind: object
summary: A family of sequence-transduction tasks placed at the regular, deterministic context-free and context-sensitive levels of the Chomsky hierarchy.
axis: [data, target]
source: "[[deletang2023neural]]"
locator: "Section 4, Tasks"
review: draft
---

The **Chomsky hierarchy sequence tasks** are sequence-transduction tasks in which an input word over a finite alphabet is mapped to an output word, and the task is placed at a level of the Chomsky hierarchy by the automaton that computes the mapping. The family includes regular tasks such as Even Pairs, Modular Arithmetic (Simple), Parity Check and Cycle Navigation; deterministic context-free tasks such as Stack Manipulation, Reverse String, Modular Arithmetic and Solve Equation; and context-sensitive tasks such as Duplicate String, Missing Duplicate, Odds First, Binary Addition, Binary Multiplication, Compute Sqrt and Bucket Sort (Table 2 of the source).

```quote
For each level of the Chomsky hierarchy, we define various sequence prediction tasks ranging from modular arithmetic (R) to binary addition (CS). We place the most emphasis on CS tasks as they are currently out of reach for state-of-the-art models and thus provide an ideal benchmark to guide future research on architecture design.
```

## Remarks

The level of a task is set by the automaton that computes the transduction, not by the class of its input or output language; the paper gives Reverse String as an example, whose input and output languages are regular but whose mapping requires a push-down transducer (Section 4). The definition is a condition on both the data and the target because the task fixes the input distribution and the correct output at once.
