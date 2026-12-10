---
type: definition
kind: property
summary: "A head of an attention layer is an induction head when, on a repeated random token sequence, it attends back to previous tokens that were followed by the current token and raises the logit of the attended token."
source: "[[olsson2022induction]]"
locator: "Key Concepts, Induction Heads; footnote 1 on the continuum"
architectures: ["[[Transformers]]"]
review: draft
---

On a sequence of tokens drawn at random and repeated, an attention head is an **induction head** when it shows two properties. **Prefix matching**: the head attends back to previous tokens that were followed by the current and/or recent tokens, so that it attends to the token which induction would suggest comes next. **Copying**: the head's output increases the logit corresponding to the attended-to token. Together they make the head promote a completion of the form `[A][B] ... [A] -> [B]`, where $A$ stands for any token of the vocabulary and $B$ for the token that followed it.

```quote
Formally, we define an induction head as one which exhibits the following two properties on a repeated random sequence of tokens: Prefix matching: The head attends back to previous tokens that were followed by the current and/or recent tokens. That is, it attends to the token which induction would suggest comes next. Copying: The head's output increases the logit corresponding to the attended-to token. [...] In other words, induction heads are any heads that empirically increase the likelihood of [B] given [A][B]...[A] when shown a repeated sequence of completely random tokens.
```

> [!notation]
> - $A$ — a token of the sequence: the pattern is $[A][B]$ followed later by $[A]$, and the head promotes $[B]$ again.

## Remarks

- The definition is empirical: the two properties are measured on random sequences, so that a head qualifies by what it does rather than by its weights. The paper notes that in practice heads do not exhibit the properties perfectly and that the measurements give a continuum, with a clear subset well above chance.
- The definition is named for induction over the context rather than over the training data: the head infers that if $A$ was followed by $B$ earlier in this context, $A$ is more likely to be followed by $B$ again here. The in-context learning score is the model-level measure that the same paper uses, and it is a difference of two losses rather than a function-class definition.
- The same paper shows that induction heads in small attention-only models are built from a previous token head and K-composition, which is the mechanism its Argument 5 uses.
- The definition says the head's *output* increases the logit of the attended token; the paper's copying evaluator measures this as the head's contribution to the residual stream, converted along the direct path to impacts on each logit.
- The source writes the completion as `[A][B] ... [A] -> [B]`; the arrows and brackets are its own notation for token sequences, not for mathematics.
