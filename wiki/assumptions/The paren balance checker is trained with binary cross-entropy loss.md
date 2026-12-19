---
type: assumption
summary: "The paren balance checker is trained to minimise the binary cross-entropy loss of the balanced-or-unbalanced label."
axis: objective
source: "[[Chan et al. 2022]]"
locator: "Paren balance results post, Data set details"
review: draft
---

The paren balance checker of [[Parenthesis sequences of up to forty parentheses]] is trained with the binary cross-entropy loss of its label, as defined in [[Binary cross-entropy loss]]. The source states this in one sentence and gives no other condition on the loss.

```quote
This model was trained with binary cross-entropy loss on a class-balanced dataset of 100k sequences of open and close parens, with labels indicating whether the sequence was balanced.
```

## Remarks

- The source names the loss but not the output activation or the regularisation, so this assumption fixes the objective and nothing else; a result that cites it should leave the output unit and any penalty unreported unless its source says.
- The definition of the loss is [[Binary cross-entropy loss]]; the weaker condition that the output unit is a logistic sigmoid with the loss averaged over the mini-batch is [[Binary cross-entropy on sigmoid outputs]], which the source of this note does not state.