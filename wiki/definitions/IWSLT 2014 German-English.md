---
type: definition
kind: object
summary: A dataset of German sentences from TED talks with their English translations, used to train and to test translation models.
axis: [data, target]
source: "[[nakkiran2021deep]]"
locator: "Appendix B.3 and Figure 8"
review: draft
---

**IWSLT 2014 German-English** is a dataset for machine translation: sentences in German, taken from TED talks, each with its translation into English. A model is trained on it to predict each token of the translation from the German sentence and the tokens before it.

```quote
The IWSLT ’14 German to English dataset contains TED Talks as described in Cettolo et al. (2012).
```

## Remarks

This note is written from the description in [[nakkiran2021deep]], who train on about 160,000 sentences of it and on smaller samples. The description of the dataset by those who made it was not opened.
