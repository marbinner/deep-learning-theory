---
type: definition
kind: object
uses: ["[[Output-value circuit]]", "[[Attention-head composition]]"]
summary: The single head that two heads become when the later one reads what the earlier one moved, with the composition of their attention patterns and of their output-value matrices.
source: "[[elhage2021mathematical]]"
locator: "Virtual Attention Heads"
architectures: ["[[Transformers]]"]
review: draft
---

A **virtual attention head** is the composition of two heads by value composition, written $h_2 \circ h_1$: the earlier head $h_1$ moves information and the later head $h_2$ reads it. The pair acts as one head with attention pattern $P^{h_2}P^{h_1}$ and output-value matrix $N^{h_2}N^{h_1}$, so it can be analysed as a single end-to-end path rather than as two heads.

```quote
Products of attention heads behave much like attention heads themselves. By the distributive property, (A^{h_2}\otimes W_{OV}^{h_2}) \cdot (A^{h_1}\otimes W_{OV}^{h_1}) = (A^{h_2}A^{h_1})\otimes(W_{OV}^{h_2}W_{OV}^{h_1}). The result of this product can be seen as functionally equivalent to an attention head, with an attention pattern which is the composition of the two heads A^{h_2}A^{h_1} and an output-value matrix W_{OV}^{h_2}W_{OV}^{h_1}. We call these “virtual attention heads”, discussed in more depth later.
```

> [!notation]
> - $P^h$ — the attention pattern of head $h$: a row-stochastic matrix over token positions, whose entry in a row and a column is the weight that the row position puts on the column position.
> - $h_2 \circ h_1$ — the virtual head formed when head $h_2$ reads, through its value projection, what head $h_1$ wrote.

## Remarks

- The source writes the attention pattern as `A^h`; this note writes $P^h$ because `A` is a token in the definition of an [[Induction head|induction head]] that this page shows. The source also calls the terms of the path expansion of the logits that correspond to value composition virtual attention heads; the definition here is of the object those terms are made of.
- There are more virtual heads than ordinary ones: the number of heads grows linearly with the number of layers, while the number of pairs grows quadratically, and in deeper models the compositions of three or more heads appear as well. The source speculates that they may matter more in larger models than in the two-layer model it analyses.