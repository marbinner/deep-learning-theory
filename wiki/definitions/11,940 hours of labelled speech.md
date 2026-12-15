---
type: definition
kind: object
family: dataset
aliases: ["11,940 hours of speech", "11,940 hours of labelled speech"]
summary: A labelled speech dataset of 11,940 hours and 8 million utterances, from Amodei et al., on which the speech recognition models of Hestness et al. are trained.
axis: [data, target]
source: "[[hestness2017deep]]"
locator: "Section 4.4"
modality: audio
task: "Transcribe audio clips into character sequences over the English alphabet and a blank symbol; the source reports per-predicted-output character error rate."
examples: 8000000
synthetic: no
review: draft
---

**11,940 hours of labelled speech** is the speech recognition dataset on which [[hestness2017deep]] train Deep Speech 2 and an attention-based speech model. It consists of 11,940 hours of speech in 8 million utterances from Amodei et al. (2016); inputs are sequences of log-spectrograms of power-normalized audio clips on 20 ms windows, and outputs are the English alphabet together with a blank symbol.

```quote
We train on shards of labeled data set comprising 11,940 hours of speech containing 8 million utterances Amodei et al. (2016).
```
