---
type: definition
kind: object
family: dataset
axis: data
summary: The 40 GB collection of web text on which GPT-2 was trained, a held-out portion of which supplies evaluation prompts.
source: "[[holtzman2020curious]]"
locator: "Section 4.1"
modality: text
task: "next-token prediction of web text"
synthetic: no
review: draft
---

**WebText** is the 40 GB collection of text scraped from the web on which GPT-2 was trained. The source's evaluation conditions on the initial paragraph of documents in a held-out portion of WebText (Section 4.1).

```quote
which was trained on WebText, a 40GB collection of text scraped from the web. [...]
Texts are generated conditionally, conditioned on the initial paragraph (restricted to 1-40 tokens) of documents in the held-out portion of WebText, except where otherwise mentioned.
```

## Remarks

The source describes WebText as a 40 GB collection of text scraped from the web and says GPT-2 was trained on it (Section 4.1). It does not give the number of documents or examples in its description; the properties that would need them are left empty.
