---
type: paper
title: "Tensor Programs IVb: Adaptive Optimization in the Infinite-Width Limit"
authors: [Greg Yang, Etai Littwin]
year: 2023
venue: "arXiv preprint"
arxiv: "2308.01814"
summary: "Derives the infinite-width limits of networks trained by Adam and other rules that treat every weight by itself, and shows that the choice between feature learning and kernel regimes exists for them too."
review: draft
---

## What it shows

- **Entrywise updates** (Section 2.1). The change of a weight in a step is $-\eta$ times a function of all gradients of this weight up to now. This contains SGD with momentum, Adam, RMSProp and Adagrad. Section 2.10.1 adds a decoupled weight decay, which gives AdamW.
- **The limit with feature learning** (Theorems 2.7.1 and 2.7.3). For fully connected networks without biases in the maximal update parametrization, with random starts, the predictions after any fixed number of steps converge almost surely as the width goes to infinity. The theorems give the equations of the limit. Theorem 2.9.30 extends this to other architectures.
- **A new kind of instruction** (Section 2.6). To write Adam as a program on lists of numbers, the paper adds outer products to which a function is applied entry by entry, because the division by the root of the mean square does not keep sums of products of lists.
- **The small constant** (Remark 2.2.6). If it is not zero, multiplying the gradients by a factor is the same as dividing the constant by it. If it is zero, the factor has no effect.
- The rules are sorted into those with feature learning and those in a kernel regime, as before for SGD (Corollary 2.8.20).

## Limits

- The functions in the rule, the derivative of the activation and the error signal have to be pseudo-Lipschitz (Assumption 2.3.2). So the ReLU is not covered. For Adam the paper writes $\sqrt{v+\varepsilon^2}$ in the denominator, because $\sqrt v+\varepsilon$ has no derivative at $v=0$.
- The statements are limits for growing width. Whether a finite network has exactly these predictions is not treated.
- What is said here was read in version 2 on arXiv, of August 2023: Sections 2.1 to 2.3, 2.7 and 2.10.1, and the statements of the theorems that are named. The proofs were not read for this note.

> [!notation]
> - $v$, $\varepsilon$ — the mean of the squares of the gradients of a weight, and the small constant.
