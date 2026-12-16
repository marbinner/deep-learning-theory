---
type: result
summary: The length complexity of C-RASP is not computably bounded, so no terminating algorithm perfectly learns a C-RASP program of known size from strings up to a computable length, already for depth-two programs.
rigor: proved
kind: corollary
provenance: published
source: "[[yang2026bounds]]"
locator: "Corollary 3.6"
assumes: ["[[A task has a fixed-size C-RASP program]]"]
independent-of: [data, architecture, initialization, objective, algorithm, regime]
uses: ["[[Length complexity]]"]
quantity: ["[[Length complexity]]"]
about: ["[[Length generalization]]"]
review: draft
---

The [[Length complexity|length complexity]] of C-RASP — the minimal function that bounds the length of a string distinguishing any two C-RASP programs of bounded size — has no computable upper bound (the source's Corollary 3.6). The source draws from this its own informal Theorem 1.1: there is no terminating algorithm that, given a C-RASP program of a known size bound, learns it perfectly from training strings of length up to a computable function of that bound, even when the program has depth two, and no such algorithm exists for transformers of depth two or beyond; the lengths of strings necessary for length generalization must grow faster than any computable function.

```quote
Corollary 3.6 . The length complexity of ${\mathsf{C\textsf{{-}}RASP}}$ is not computably bounded.
```

## Proof

The source proves it in its Section 3. Language emptiness for C-RASP is undecidable (its Theorem 3.1), by reduction from the solvability of Diophantine equations, whose undecidability is Matiyasevich's solution to Hilbert's Tenth Problem. A computable bound on the length complexity would make language equivalence, and so emptiness, decidable (its Lemma 4.5, from Chen et al. 2025), which contradicts Theorem 3.1.

## Remarks

- The corollary and the algorithmic conclusion are two statements of the source, not one: Corollary 3.6 says the length complexity of C-RASP is not computably bounded, and the informal Theorem 1.1, whose own heading calls it an "Informal version of Corollary 3.6", says what that means for learning. The step between them is Proposition 2.6 of the source, citing Lemma 3.4 of Chen et al. (2025): for a representation scheme with decidable membership, a computable upper bound on the length complexity exists if and only if language equivalence is decidable, which holds if and only if emptiness is decidable. The note's `locator` names the corollary, which is what the quote block quotes.
- The result is about the learnability of the language class, not about gradient descent on a particular model: it says no algorithm can be guaranteed to learn every C-RASP program of a known size from a computable prefix of its language. It does not say that no transformer length-generalizes on any such task.
- The bound $c$ is the same symbol as the size bound of [[A task has a fixed-size C-RASP program]]: the learner knows it, and the length needed to distinguish two programs of size at most $c$ grows with $c$.
- The source complements it with a positive fragment: on C-RASP+, equivalent to fixed-precision transformers, the length complexity is exponential in the size of the program and the bound is optimal (its Theorem 4.7), and [[zetzsche2026length]] prove the compressed length complexity of $\text{C-RASP}_{+}$ and $\text{C-RASP}_{1}$ is polynomial.
- The source states its result for $(1,\log n)$-precision transformers, the class it shows defines exactly the languages C-RASP defines (its Section 4, Theorem 5.1); the transformer reading is the depth-preserving equivalence of Yang et al. (2025), not a claim about transformers of any precision, and still not a claim about trained weights.
- The conjecture of [[zhou2023what]] asks whether a trained transformer length-generalizes when the task has a short program. This result does not address it: it is about the languages a class defines and about algorithms that learn them, and the source mentions the conjecture only to cite it, without drawing a conclusion from the bound.