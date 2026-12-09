---
type: definition
kind: object
summary: A dataset of English sentences with their French translations, from the translation task of WMT 2014, used to train and to test translation models.
axis: [data, target]
source: "[[nakkiran2021deep]]"
locator: "Appendix B.3 and Figure 8"
review: draft
---

**WMT 2014 English-French** is a dataset for machine translation: sentences in English, each with its translation into French, from the translation task of WMT 2014. A model is trained on it to predict each token of the translation from the English sentence and the tokens before it.

```quote
The WMT ’14 English to French dataset is taken from http://www.statmt.org/wmt14/translation-task.html.
```

## Remarks

This note is written from the description in [[nakkiran2021deep]], who train on a sample of 200,000 sentences of it. The description of the dataset by those who made it was not opened.
