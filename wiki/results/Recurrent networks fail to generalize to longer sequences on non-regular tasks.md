---
type: result
summary: On a benchmark across the Chomsky hierarchy, plain RNNs solve regular tasks but fail to generalize to longer sequences on non-regular tasks, while LSTMs solve some counting tasks and stack- or tape-augmented networks generalize further.
rigor: empirical
provenance: published
source: "[[deletang2023neural]]"
locator: "Abstract and Section 5.1, Table 2"
assumes: ["[[Chomsky hierarchy sequence tasks]]", "[[Adam]]", "[[Cross-entropy loss]]", "[[No explicit regularization]]", "[[Training on shorter sequences than tested]]"]
unreported: ["initialization"]
about: ["[[Computational power of recurrent networks]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

On the [[Chomsky hierarchy sequence tasks]], trained on strings up to the training range and tested on longer strings, the plain RNN solves the regular tasks but fails to generalize to the deterministic context-free and context-sensitive tasks. LSTMs solve the regular tasks and some counting tasks, including the context-sensitive Bucket Sort, and the Stack-RNN and Tape-RNN generalize on the context-free and context-sensitive tasks, with exceptions the paper names. The finding is a match, with exceptions, between the level of a task in the Chomsky hierarchy and the memory that an architecture provides.

```quote
RNNs and Transformers fail to generalize on non-regular tasks, LSTMs can solve regular and counter-language tasks, and only networks augmented with structured memory (such as a stack or memory tape) can successfully generalize on context-free and context-sensitive tasks.
```

## Method

The study trains 20,910 models on 15 sequence-transduction tasks: regular tasks (Even Pairs, Modular Arithmetic (Simple), Parity Check, Cycle Navigation), deterministic context-free tasks (Stack Manipulation, Reverse String, Modular Arithmetic, Solve Equation) and context-sensitive tasks (Duplicate String, Missing Duplicate, Odds First, Binary Addition, Binary Multiplication, Compute Sqrt, Bucket Sort). The architectures are a single-layer RNN with hidden size 256, a single-layer LSTM of the same size, Stack-RNN and Tape-RNN controllers of the same size, and transformers with five blocks and embedding dimension 64; the paper also reports convolutional networks, Stack-LSTMs and other variants in the appendix. Training minimizes the average [[Cross-entropy loss]] with [[Adam]] and no explicit regularization (the transformers are the exception), with a training range of 40 symbols and tests on lengths from 41 to 500, over 10 initialization seeds and three learning rates; the score is the accuracy averaged over the unseen lengths and maximized over the seeds and learning rates (Section 4 and Appendix A). The initialization distribution is not reported.

## Remarks

The paper says the match is not perfect: some architectures fail at their supposed level, such as the Stack-RNN on Solve Equation, and some exceed it, such as the Stack-RNN on Bucket Sort (Section 5.1). The abstract's "only networks augmented with structured memory" is qualified in Section 5.3, where LSTMs solve Bucket Sort (CS) almost perfectly. The score is a maximum over seeds and learning rates, so it measures whether an architecture can find a solution, not the average run. The paper does not prove that an architecture cannot represent a task; it measures whether training on the shorter strings finds a solution that extrapolates.
