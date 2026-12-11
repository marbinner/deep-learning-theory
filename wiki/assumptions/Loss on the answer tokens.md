---
type: assumption
axis: objective
summary: The training loss is computed on the tokens of the answer alone, and the tokens of the context, the question and the instruction carry none of it.
source: "[[an2024make]]"
locator: "Section 2.2"
review: draft
---

The training objective is computed on the tokens of the answer alone: the tokens of the long context, the question and the instruction are not part of the loss, and only the tokens of the answer are.

```quote
We perform In2 training in the instruction-tuning paradigm: the long contexts and questions are used as instructions, and the loss on the answer parts are used to update the model.
```

## Remarks

The paper says which tokens the loss is computed on and does not name the loss function. Instruction tuning in this form is otherwise unconstrained by the condition: the loss could be the cross-entropy of the next token on those tokens, which is the usual choice, but the paper does not say so.
