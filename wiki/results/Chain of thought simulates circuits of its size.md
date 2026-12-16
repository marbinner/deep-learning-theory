---
type: result
summary: Problems solvable by boolean circuits of size T(n) are solvable by a constant-depth constant-precision decoder-only transformer with T(n) chain-of-thought steps and O(log n) embedding; polynomial steps give exactly P/poly.
rigor: proved
kind: theorem
provenance: published
source: "[[li2024chain]]"
locator: "Theorem 3.3"
uses: ["[[CoT complexity class]]"]
independent-of: ["target"]
architectures: ["[[Transformers]]"]
about: ["[[Chain-of-thought expressivity]]"]
review: draft
---

Let $T: \mathbb{N}^{+} \to \mathbb{N}^{+}$ be any polynomial function. Every decision problem solvable by boolean circuits of size $O(T(n))$ on inputs of length $n$ belongs to the [[CoT complexity class|class]] $\mathsf{CoT}[T(n), \log n, 1]$: a constant-depth decoder-only transformer with constant bits of precision and of exponent, embedding size $O(\log n)$ and $T(n)$ steps of [[Chain of thought|chain of thought]] solves it. In particular, with polynomially many steps the class is exactly the problems solvable by polynomial-size circuits, $\mathsf{P}/\mathsf{poly} = \mathsf{CoT}[\mathsf{poly}(n), \log n, 1]$, and it is strictly larger than the class without chain of thought under the standard hardness assumption $\mathsf{TC}^{0} \subsetneq \mathsf{P}/\mathsf{poly}$. The construction spends one step per gate of the circuit: the embedding holds the description of one gate (its identifier, its type and the identifiers of its two input gates), the chain of thought is the sequence of gate values in increasing order of identifier, attention retrieves the values of the two input gates, and a feedforward network computes the value of the current gate, which is written as the next token. Writing the output back as input resets the effective depth, which is why the simulation escapes the constant-depth bound. The construction's embedding size is $\Theta(\log n)$: the paper notes that $\log n$ embedding is what its position embeddings for $n$ inputs need, and that $\Theta(\log n)$ suffices to store the description of one gate (both in Section 3.4).

```quote
Theorem 3.3 . For any polynomial function $T:\mathbb{N}^{+}\to\mathbb{N}^{+}$, ${\mathsf{SIZE}}[T(n)]\subseteq\mathsf{CoT}[T(n),\log n,1]$. In particular, $\mathsf{P}/{\mathsf{poly}}=\mathsf{CoT}[{\mathsf{poly}}(n),\log n,1]$.

Compared to Theorems 3.1 and 3.2, Theorem 3.3 shows that allowing polynomial steps of CoT strictly makes constant-depth, constant-precision, decoder-only transformer more expressive and log-precision transformers more expressive under a standard hardness assumption that ${\mathsf{TC}}^{0}\subsetneq\mathsf{P}/{\mathsf{poly}}$.
```

## Proof

The source proves Theorem 3.3 in Section 3.4, the full proof in Section E.1 of Appendix E: one decoding step simulates one gate of the circuit, the position embedding holds the description of the gate to compute, the chain of thought holds the gate values in increasing order of identifier, and attention plus a feedforward network computes each gate value from its two inputs; writing each value back as the next input resets the effective depth ([[li2024chain]], Sections 3.4 and E.1).

## Remarks

- The class $\mathsf{CoT}$ is non-uniform (a transformer per input length), so the equality with $\mathsf{P}/\mathsf{poly}$ is a statement about families of transformers; the source contrasts this with the uniform classes of earlier work in its Appendix G.
- Corollary 3.4 of the source: every regular language belongs to $\mathsf{CoT}[n, \log n, 1]$, because a finite automaton is simulated by a linear-size circuit. Theorem 3.5 of the source, assuming $\mathsf{TC}^{0} \subsetneq \mathsf{NC}^{1}$, makes this concrete: the word problem of the permutation group $S_5$ is in $\mathsf{CoT}[n, \log n, 1]$ but not in $\mathsf{T}[\mathsf{poly}(n), \log n]$, whose third argument is the number of exponent bits, so it is the class of constant-depth transformers without chain of thought that work with log bits of precision and $0$ exponent bits, fixed point. The proof of Theorem 3.5 goes through Theorem 3.2, which the source states for fixed point, and whether the class with log exponent bits, $\mathsf{T}[\mathsf{poly}(n), \log n, \log n]$, solves the word problem the source leaves open (Section 3.3).
- The source explains the dots-only ablation of [[wei2022chain]] with this construction: writing the output token back to the next input position resets the depth of the intermediate output to $0$, so a model prompted to output only a sequence of dots equal to the number of tokens needed to solve the problem writes no value back and performs no better than answering directly.
- Theorems 3.7 to 3.9 of the source extend the picture to $\mathsf{poly}(n)$ embedding size: $T(n)$ steps give exactly circuits of size $1 + T(n)$ with oracle gates from $\mathsf{TC}^{0}$ (log precision) or $\mathsf{AC}^{0}$ (constant precision), and for each fixed $k$ the widening from $\log n$ to $\mathsf{poly}(n)$ embedding strictly enlarges what $n^k$ steps solve.