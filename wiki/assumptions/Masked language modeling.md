---
type: assumption
summary: The model is pretrained to predict a token that is replaced by a mask from the tokens around it, and its representations of text are then probed.
axis: target
source: "[[elazar2021amnesic]]"
locator: "Section 3.1"
review: draft
---

The model is a **masked language model**: it was pretrained to predict a word that is hidden from its context, and the properties that probes read from its representations are annotations of that text. The source uses this to ask which of the properties of a word its representation uses when it predicts that word, in place of asking which properties can be decoded from the representation.

```quote
We use our proposed method to investigate BERT Devlin et al. (2019), [...] a popular and competitive masked language model (MLM) which has recently been the subject of many analysis works [...] While most probing works focus on the ability to decode a certain linguistic property of the input text from the representation, we aim to understand which information is being used by it when predicting words from context.
```

## Remarks

The assumption restricts the target: the model's pretraining task is the prediction of a masked word, not the next word of a sequence. The source also runs the same analysis on masked input representations, in which each word is encoded with itself replaced by the mask; that is a choice of experiment and is stated in the results that use it, not part of this assumption.

The paper studies BERT-base-uncased. The assumption is about the pretraining objective, and another masked language model meets it too.