---
type: result
summary: Every regular language is recognized by a decoder-only projected pre-norm transformer with strict causal saturated attention in |x| + 1 decoding steps, so a linear number of chain-of-thought steps recognizes every regular language.
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2024expressive]]"
locator: "Theorem 1"
uses: ["[[Chain of thought]]"]
architectures: ["[[Transformers]]"]
about: ["[[Chain-of-thought expressivity]]"]
review: draft
---

Let $L$ be any regular language over a finite alphabet, and let the input be the begin-of-sequence token followed by the string $x$ of length $n$. There is a decoder-only transformer with projected pre-norm and strict causal saturated attention, with or without positional encodings, that checks whether $x \in L$ with $n + 1$ decoding steps: one step per input token plus one, emitting the state of a finite automaton that recognizes $L$ as intermediate tokens and then the answer. The construction is idealized in the ways the source names: saturated attention (every attention score is $0$ or the reciprocal of the source's `v`), strict causal masking (position $i$ attends to tokens up to $i - 1$ but not to itself), and projected pre-norm (each sublayer applies a linear projection before its layer-norm). Read against the upper bound that log-precision transformers without decoding steps sit in uniform $\mathsf{TC}^{0}$, the theorem is a conditional separation: assuming $\mathsf{TC}^{0} \neq \mathsf{NC}^{1}$, transformers without decoding steps cannot recognize all regular languages, while a linear number of steps recognizes them all.

```quote
For any regular language $L$. there is a decoder-only projected pre-norm transformer with strict causal saturated attention (with or without positional encodings) that, on input $\x$, [...]
```

> [!notation]
> - $\mathsf{TC}$ — the class of problems solvable by constant-depth polynomial-size boolean circuits with majority gates; $\mathsf{TC}^{0}$ is the class at depth constant in the input length.
> - $\mathsf{NC}$ — the class of problems solvable by constant-depth polynomial-size boolean circuits of fan-in two; $\mathsf{NC}^{1}$ allows logarithmic depth.
> - $\mathsf{CoT}$ — the class of problems a constant-depth decoder-only transformer solves with the stated resources: [[CoT complexity class]] gives the class four arguments (the number of steps, the embedding size, the bits of precision and the bits of exponent), and [[merrill2024expressive]] gives it the number of decoding steps as its only argument.
> - $\mathsf{SPACE}$ — the class of languages decidable with the stated space; $\mathsf{SPACE}(f(n))$ allows $O(f(n))$ work cells on inputs of length $n$.

## Proof

The source proves Theorem 1 in Section 3.2: a finite-state automaton recognizing $L$ is simulated one step per decoding step, the current state being written as the next intermediate token by the layer-norm hash that retrieves and compares state values, and the answer is emitted after the final state ([[merrill2024expressive]], Section 3.2).

## Remarks

- The proof simulates one step of the automaton per decoding step with a layer-norm hash: the intermediate tokens encode the current state, and each step retrieves the state and the input symbol and computes the next state with a feedforward network (Section 3.2 of the source).
- The same paper shows the step is not the whole story for larger problems: with $t(n)$ steps a transformer simulates a Turing machine that runs $t(n)$ steps (Theorem 2, Corollary 2.1), and the bound $\mathsf{CoT}(t(n)) \subseteq \mathsf{SPACE}(t(n) + \log n)$ (Theorem 4) keeps linear-step transformers within the context-sensitive languages.
- The construction is an expressiveness result: the source states that its lower bounds do not imply that a transformer can learn to use intermediate steps effectively (Section 5).