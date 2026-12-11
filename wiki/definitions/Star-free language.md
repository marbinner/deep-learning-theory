---
type: definition
kind: object
summary: "A regular language definable without the Kleene star, equivalently one definable in first-order logic with the order relation."
source: "[[sarrof2024expressive]]"
locator: "Definition 3.3"
review: draft
---

A regular language over a finite alphabet is **star-free** if it can be defined from the empty set, the empty string, individual symbols and Boolean combinations of such languages by concatenation, without the Kleene star. A regular language is star-free exactly when it is definable in first-order logic with the order relation and no other predicate on positions. Languages that require counting modulo some integer are not star-free; Parity is the standard example.

```quote
A regular language is star-free if it can be defined using regular expressions involving only the empty set, the empty string, individual symbols, concatenation, and Boolean combinations – avoiding the Kleene star operation.
```

## Remarks

- The source notes that some languages written with a star are star-free, such as the language of alternating zeros and ones (footnote 2 of Section 3.3).
- The equivalence with first-order definability is Schützenberger's theorem, which the source cites (Section 3.3).
- The class is the one that [[A state space model with a nonnegative gate models exactly the star-free regular languages|the characterization]] names; it is a property of a language, not of a model, and so has no `axis`.
