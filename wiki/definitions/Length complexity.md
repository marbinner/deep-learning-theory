---
type: definition
kind: quantity
summary: The length complexity of a hypothesis class with respect to a representation scheme is the minimal function that, for every bound on the description size, gives a string length that distinguishes any two hypotheses of that size.
source: "[[yang2026bounds]]"
locator: "Definition 2.5"
review: draft
---

Given a hypothesis class — a set of functions on strings — and a representation scheme that assigns to each hypothesis the language it defines, the **length complexity** of the class with respect to the scheme is the minimal function from description-size bounds to string lengths such that any two hypotheses whose descriptional complexity is at most $c$ are distinguished by some string of length at most that function of $c$: one defines the language of one hypothesis and not the other. The descriptional complexity of a hypothesis is its size in the representation scheme.

> [!notation]
> - $c$ — the known upper bound on the descriptional complexity, in the representation scheme, of the program that defines the target language; the source receives it as the maximum descriptional complexity in step 1 of its procedure.

```quote
Definition 2.5 (Length complexity) . Given a hypothesis class $\mathcal{H}$ and a representation scheme ${\mathcal{L}}$ for $\mathcal{H}$, the length complexity of $\mathcal{H}$ with respect to ${\mathcal{L}}$ is the minimal function $f_{\mathcal{L}}\colon\mathbb{N}\to\mathbb{N}$ such that for any two hypotheses with descriptional complexity (with respect to ${\mathcal{L}}$) at most ${c}$, there is a string of length at most $f_{\mathcal{L}}({c})$ that distinguishes them.
```

## Remarks

- If the function has a computable upper bound, then for one hypothesis of known descriptional complexity a computable bound on the length complexity gives, in principle, a terminating procedure that learns it perfectly from the training strings of length up to the bound that its size demands, provided membership is decidable for the representation scheme: the source lists the procedure in four steps (Section 2.5) and says its third step is computable because membership is decidable for the scheme. The bound leaves no such procedure when it is not computable, even though the bound exists.
- The source states decidable membership as an assumption about its own setting: it takes a representation scheme for which checking whether a given string belongs to the language of a given program is decidable, which holds for C-RASP and for any equivalent representation of C-RASP, for example $(1,\log n)$-precision transformers (its Section 2, just before Section 3).
- The definition measures how long the strings are that separate two hypotheses, not how long training must run; the source applies it to C-RASP and to $(1,\log n)$-precision transformers, whose languages coincide (its Section 1).
- [[zetzsche2026length]] refine the same quantity for the fragments $\text{C-RASP}_{+}$ and $\text{C-RASP}_{1}$ with compressed words, and show their compressed length complexity is polynomial (its Theorem 2).