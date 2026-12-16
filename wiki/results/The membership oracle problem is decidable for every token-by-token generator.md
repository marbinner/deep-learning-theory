---
type: result
summary: "For every token-by-token generator, including next-token language models, the problem of deciding whether a string can be output is decidable."
rigor: proved
kind: theorem
provenance: published
source: "[[kalavasis2024limits]]"
locator: "Theorem 3.4"
assumes: ["[[Statistical language generation (definition)]]", "[[Token-by-token generator (definition)]]"]
uses: ["[[Membership oracle problem of a generator (definition)]]"]
independent-of: [architecture, initialization, objective]
about: ["[[Language generation in the limit]]"]
review: draft
---

For every [[Token-by-token generator (definition)|token-by-token generator]], the [[Membership oracle problem of a generator (definition)|membership oracle problem]] $\mathsf{MOP}$ is decidable.

```quote
For any token-by-token generator $\mathpzc{G}$, $\mathsf{MOP}{}(\mathpzc{G})$ is decidable.
```

## Remarks

A token-by-token generator is defined by a randomized Turing machine that halts on every input and produces one token at each step. The source notes that this class includes next-token language models and systems that call other models or tools, since the machine can simulate them but has no computational cost restriction. The task of deciding whether a string lies in the support is nontrivial because the machine may generate strings of unbounded length; the source proves decidability in Section 6.

This result makes the impossibility theorem [[For a non-identifiable collection no generator with decidable membership oracle problem achieves breadth]] apply to token-by-token generators, and in particular to next-token language models.
