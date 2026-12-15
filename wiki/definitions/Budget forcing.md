---
type: definition
kind: procedure
summary: "A decoding intervention that enforces a maximum thinking length by inserting the end-of-thinking delimiter or a minimum by suppressing it and appending “Wait”."
axis: algorithm
source: "[[muennighoff2025s1]]"
locator: "Section 3.1"
review: draft
---

**Budget forcing** is a decoding-time procedure that enforces a maximum and/or minimum number of thinking tokens. To enforce a maximum it appends the end-of-thinking token delimiter and optionally “Final Answer:” so that the model exits the thinking stage early. To enforce a minimum it suppresses the end-of-thinking token delimiter and optionally appends “Wait” to the current reasoning trace, so that the model continues thinking instead of ending.

```quote
We propose a simple decoding-time intervention by forcing a maximum and/or minimum number of thinking tokens. Specifically, we enforce a maximum token count by simply appending the end-of-thinking token delimiter and optionally “Final Answer:” to early exit the thinking stage and make the model provide its current best answer. To enforce a minimum, we suppress the generation of the end-of-thinking token delimiter and optionally append the string “Wait” to the model’s current reasoning trace to encourage the model to reflect on its current generation. Figure 3 contains an example of how this simple approach can lead the model to arrive at a better answer.
```

## Remarks

- The procedure is applied to the s1-32B model, which was fine-tuned on 1,000 reasoning traces before budget forcing is used at inference ([[muennighoff2025s1]], Abstract, Sections 3.1 and 4.2).
- The paper reports that suppressing the delimiter too often can make the model repeat itself in loops rather than continue reasoning ([[muennighoff2025s1]], Section 4.2), and that the method eventually flattens and is constrained by the context window (Section 6.2).
