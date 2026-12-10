---
type: definition
kind: object
summary: "An attention head is a previous token head when it copies information from the previous token into the next token; the paper scores heads empirically for how much of their attention goes from token $i$ to token $i-1$."
source: "[[olsson2022induction]]"
locator: "Introduction; Argument 5, Summary of Reverse Engineering; Model Analysis Table, head evaluators"
architectures: ["[[Transformers]]"]
review: draft
---

An attention head is a **previous token head** when it copies information from the previous token into the next token. In the models of [[olsson2022induction]] it is the first head of the two-head circuit: it writes information about the previous token into each token, so that the key of a later [[Induction head|induction head]] can be built from the token before the token it attends to. The paper scores heads empirically for how much of their attention goes from token $i$ to token $i-1$.

```quote
Mechanically, induction heads in our models are implemented by a circuit of two attention heads: the first head is a "previous token head" which copies information from the previous token into the next token, while the second head (the actual "induction head") uses that information to find tokens preceded by the present token.
```

## Remarks

- The head is defined by what it does, not by its weights: the previous-token evaluator averages the entries of the attention pattern that attend from token $i$ to token $i-1$, and is a score with no threshold.
- The most basic form of an induction head K-composes with an earlier previous token head, reading the subspace that head writes to; the paper does not assign the two heads to particular layers in its own text.
- A previous token head can also serve as an algorithmic component of a future induction head in a later layer; it is not itself an induction head.