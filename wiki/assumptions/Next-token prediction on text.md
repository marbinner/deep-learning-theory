---
type: assumption
axis: target
summary: The model is a language model trained to predict the next token of a sequence of text.
source: "[[engels2024not]]"
locator: "Section 1"
review: draft
---

The target is the next token of a sequence of text: the model reads the tokens that precede a position and is trained to predict the token at it, on a corpus of natural text. The condition says nothing about the architecture, the optimizer or the corpus beyond its being text; a decoder-only transformer trained this way meets it.

```quote
Language models trained for next-token prediction on large text corpora have demonstrated remarkable capabilities, including coding, reasoning, and in-context learning (Bubeck et al., 2023; Achiam et al., 2023; Anthropic, 2024; Team et al., 2023).
```

## Remarks

The condition is about the target alone: it does not say how the model is built or how it is trained, and it is met by any language model whose training objective is the next token of natural text.
