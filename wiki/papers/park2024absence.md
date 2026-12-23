---
type: paper
title: "Absence of Closed-Form Descriptions for Gradient Flow in Two-Layer Narrow Networks"
authors: [Yeachan Park]
year: 2024
venue: "arXiv preprint"
arxiv: "2408.08286"
summary: "States that no formula built from elementary functions and integrals describes the gradient flow of a network with one hidden neuron for all starts, with an argument by differential Galois theory in complex time."
review: draft
---

## What it shows

The network has one input, one hidden neuron and four parameters, and it is trained by gradient flow on the squared loss. The question is whether one formula in the time and the start can describe all its training runs. The allowed formulas are the Liouvillian functions. These are built in finitely many steps from algebraic operations, exponentials and antiderivatives (Definition 8).

- **Condition.** The activation is analytic. At some real point its derivative is zero, while its value and its second derivative are not (Assumption 1). The hyperbolic tangent has no such point.
- **No integrability.** If also the training inputs do not add up to zero, the paper states that the flow is not integrable in the sense of Bogoyavlenskij, with meromorphic first integrals and vector fields (Theorem 1).
- **No formula.** Consider the linear equation for small perturbations of one solution. If it has no Liouvillian solution, then no Liouvillian function of the time and the start describes the whole flow (Theorem 2). From this the paper concludes that the network has no such formula (Corollary 1).

**Use of complex time.** The time and the parameters are complex numbers throughout. The paper says that this is for generality and that real training is a restriction of it (Section 3). The proof follows one explicit solution, on which the hidden neuron gives the same output for all inputs. Along it, the output weight and the output bias relax exponentially, and the other two parameters rest (Eq. 24). The perturbations of this solution satisfy a linear differential equation in the complex plane. Differential Galois theory then decides whether that equation can be solved by Liouvillian functions (Lemmas 1 and 2).

## Limits

- **The proof has gaps as printed.** They were found by recomputing its steps for this note.
  - The last step applies Lemma 1 to Eq. (31), where one coefficient is given as $-1/4$ (Lemma 7). The computation gives $3/4$. With this value the condition of Lemma 1 fails, so the lemma does not apply.
  - With one training example, or with equal labels, the equation for the perturbations is solved by the exponential of a matrix. The proof says that it has no Liouvillian solution whenever the inputs do not add up to zero.
  - The results may still be true. This note reports them as the paper's claims.
- Softplus is named as an example for Assumption 1 (Section 4). Its derivative is never zero on the real line, so it does not satisfy the assumption.
- The result is about one formula for all starts. Single solutions can be elementary, and the one in the proof is.
- The solutions are assumed to exist for all complex times (Definition 1). The paper does not ask where they have singularities or how large they get.
- The absence of a formula does not mean that a path is hard to approximate or needs many dimensions. The paper says itself that the flow is not chaotic (Section 1).
- For larger networks the paper has only a conjecture (Section 6).

This note describes the only arXiv version, of August 2024.
