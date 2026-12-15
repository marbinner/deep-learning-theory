---
type: paper
title: "Transformers Can Do Arithmetic with the Right Embeddings"
authors: [Sean McLeish, Arpit Bansal, Alex Stein, Neel Jain, John Kirchenbauer, Brian R. Bartoldson, Bhavya Kailkhura, Abhinav Bhatele, Jonas Geiping, Avi Schwarzschild, Tom Goldstein]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2405.17399"
summary: Proposes Abacus embeddings, which give every digit of the same significance the same learned position embedding, and reports that models trained on 20-digit operands generalize to 120-digit addition.
review: draft
---

## What it shows

- Proposes Abacus embeddings: learned positional embeddings that encode each digit's position within its own number, shared by all digits of the same significance and randomized over a start offset during training; decoder-only models trained on at most 20-digit operands generalize to 120-digit addition, a 6x extrapolation, which the paper says is, to its knowledge, the longest sequences on which learned addition has been demonstrated (Section 1).
- Reports that the difficulty of addition in prior work stems from the model's inability to represent the exact position of a digit within a long sequence of digits (Section 1).
- Reports that input injection, skip connections that add the embedded inputs to the input of every decoder layer, cuts generalization errors by half over the Abacus baseline, and that looped transformers with input injection and progressive loss reach the best out-of-distribution accuracy (Sections 1, 3.2).
- Extends the embeddings to integer multiplication up to 15 digits and to sorting arrays of numbers, with mixed results on sorting (Sections 4.2 to 4.4).

## Limits

The paper studies addition, subtraction, multiplication and sorting on synthetic tasks with operands up to 160 digits and no natural-language data; it says a larger study including natural language would be needed to see how the embeddings behave on heterogeneous tasks (Limitations). The Abacus embeddings are absolute: the paper says they technically cannot generalize beyond the relative positions seen during training, and the offset randomization hyperparameter $k$ caps the extrapolation (Section 3.1, Appendix A.5).