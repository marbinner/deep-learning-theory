---
type: result
summary: "For every non-trivial, non-identifiable countable language collection, no generator with decidable membership oracle problem achieves breadth at any rate, though consistent generation without breadth is possible at an exponential rate."
rigor: proved
kind: theorem
provenance: published
source: "[[kalavasis2024limits]]"
locator: "Theorem 3.3"
assumes: ["[[Statistical language generation (definition)]]", "[[Membership oracle problem of a generator (definition)]]"]
excludes: ["[[Breadth of a generating algorithm (definition)]]"]
uses: ["[[Consistency of a generating algorithm (definition)]]", "[[Identification in the limit (definition)]]", "[[Non-trivial collection for generation (definition)]]"]
independent-of: [architecture, initialization, objective]
about: ["[[Language generation in the limit]]"]
review: draft
---

Let $\mathcal{C}$ be a countable collection of languages that is [[Non-trivial collection for generation (definition)|non-trivial for generation]] and not [[Identification in the limit (definition)|identifiable in the limit]], in the [[Statistical language generation (definition)|statistical language generation]] setting. For every generating algorithm whose [[Membership oracle problem of a generator (definition)|membership oracle problem]] is decidable:

- no such algorithm achieves [[Breadth of a generating algorithm (definition)|breadth]] from $\mathcal{C}$ at any rate;
- there is such an algorithm that is [[Consistency of a generating algorithm (definition)|consistent]] without breadth at rate $\mathrm{e}^{-n}$, and no generating algorithm can achieve a faster rate than $\mathrm{e}^{-n}$.

Conversely, if $\mathcal{C}$ is non-trivial for generation and identifiable in the limit, then for every function $g(n)=o(n)$ there is such an algorithm that achieves breadth at rate $\mathrm{e}^{-g(n)}$.

```quote
#### Theorem 3.3 .

Let $\mathfrak{G}$ be the set of all generating algorithms $(\mathpzc{G}_{n})$ for which $\mathsf{MOP}{}(\cdot)$ is decidable (Definitions 5 and 6).
For every collection of countably many languages $\euscr{L}$ that is non-trivial for generation (Definition 18) and not identifiable in the limit:

- •

No generating algorithm in $\mathfrak{G}$ generates with breadth from $\euscr{L}$ at any rate; and

- •

There is a generating algorithm in $\mathfrak{G}$ that generates consistently without breadth from $\euscr{L}$ at rate $e^{-n}.$
Conversely, no generating algorithm (even outside of $\mathfrak{G}$) can generate
at a rate faster than $e^{-n}.$

Further, for any collection of countably many languages $\euscr{L}$ that is non-trivial for generation (Definition 18) and identifiable in the limit, and for any $g(n)=o(n),$ there is a generating algorithm in $\mathfrak{G}$ that generates with breadth from $\euscr{L}$ at rate $e^{-g(n)}$.
Conversely, no generation algorithm can generate consistently at a rate faster than $e^{-n},$ even without the breadth requirement.
```

## Remarks

The proof reduces breadth to identification by using membership queries to the generator's support to certify which candidate language is correct; the source proves the statistical identification rate dichotomy in Section 5 and the breadth impossibility in Section 6. The decidable membership oracle problem is a property of the generator only; the person training or using the generator does not need access to the decider.

The theorem leaves open how broad the class of generators with decidable membership oracle problem is; [[The membership oracle problem is decidable for every token-by-token generator]] shows that it includes next-token models. The source also proves online analogues and extensions to relaxed notions of breadth in Sections 3.3 and 6.
