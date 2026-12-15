---
type: definition
kind: object
summary: A part-of-speech tag assigned to a word or word-piece, used as the concept erased in concept scrubbing and as one of 18 coarse Universal Dependencies tags in the amnesic-probing experiment.
axis: target
source: "[[belrose2023leace]]"
locator: "Sections 5.3 and 6.1"
review: draft
---

A **coarse part-of-speech label** is a part-of-speech tag such as noun or verb attached to a word or word-piece of a text, used as the concept label $z$ in the concept-scrubbing experiments of [[belrose2023leace]]; in its amnesic-probing experiment the source uses 18 coarse tags from the English Universal Dependencies dataset.

```quote
We use part-of-speech (POS) tags as our concept of interest. We collect sentences and their coarse POS tags (“Noun”, “Verb” etc.; 18 in total) from the English Universal Dependencies dataset [27]. [...] Since neither corpus comes with part-of-speech tags, we use the model from the SpaCy library [19] to automatically generate Universal Dependency tags [23].
```

> [!notation]
> - $z$ — the random vector of concept labels, taking values in $\mathbb{R}^k$.

## Remarks

- The source describes 18 coarse Universal Dependency tags for the amnesic-probing dataset and says the concept-scrubbing tags were generated with SpaCy's Universal Dependency tagger (Sections 5.3 and 6.1).
