---
type: result
summary: "For a regular language, a state space model with a nonnegative gate predicts it at all input lengths at finite precision exactly when the language is star-free."
rigor: proved
kind: theorem
provenance: published
source: "[[sarrof2024expressive]]"
locator: "Theorem 3.4"
assumes: ["[[State space model layer]]", "[[Nonnegative gate]]", "[[Fixed-precision arithmetic]]", "[[Formal-language recognition task]]"]
independent-of: [initialization, objective, algorithm, regime]
about: ["[[Expressivity of state space models]]", "[[Memory for selective recall]]"]
review: draft
---

Let a language be regular. Then it is [[star-free language|star-free]] if and only if there is a stack of [[state space model layer|state space model layers]] that satisfies the [[nonnegative gate]] condition, is held to [[fixed-precision arithmetic]], and predictively models the language at every input length, in the sense of a [[formal-language recognition task]]. The two notions of recognition and predictive modeling coincide for the regular languages here.

```quote
Let $\mathcal{L}$ be a regular language. The following are equivalent:
[...]
There is an SSM satisfying nonnegative that predictively models $\mathcal{L}$ at all input lengths, at finite precision
[...]
$\mathcal{L}$ is star-free. The proof in Appendix B.3 uses the Krohn-Rhodes theorem (Krohn and Rhodes, 1965) to reduce all star-free languages to flip flop-like state tracking.
```

## Proof

In the source, Appendix B.3. For the forward direction, the Krohn–Rhodes theorem reduces every star-free language to flip-flop-like state tracking, which the construction of Theorem 3.1 realizes in a state space model. For the converse, a model with a nonnegative gate cannot count modulo an integer, so it cannot model a language that requires such a count; Parity is the example of Theorem 3.2.

## Remarks

- The characterization is decidable: Schützenberger's theorem gives a criterion on the minimal automaton of the language, which the source cites (Section 3.3).
- The result is about the regular languages only. It does not say that every language a state space model can model is regular, and the counter languages of Theorem 3.5 are beyond it: the source classifies them as basic context-free (Dyck-1, `$a^{n}b^{n}$`) or context-sensitive (e.g., `$a^{n}b^{n}c^{n}$`, which it notes is not context-free).
- The comparison with transformers is not an equality of classes: a masked unique-hard-attention transformer also recognizes exactly the star-free languages (Angluin et al. 2023, as the source cites), but known length-generalizing transformer constructions cover only smaller subclasses, so the source expects the advantage of state space models to lie in length generalization rather than in the class itself (Section 3.3).
- The result assumes finite precision and a nonnegative gate; a model whose transitions are complex-valued and evade both the nonnegative and the time-invariant conditions can represent all regular languages known to be in the class of constant-depth threshold circuits, `$\mathsf{TC}^{0}$` (Theorem B.22), though the source does not use that theorem, as no implemented model is known to have that property, and a gate that may be negative recognizes Parity (Section 3.2).
