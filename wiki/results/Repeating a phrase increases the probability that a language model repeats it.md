---
type: result
summary: In GPT-2, the probability of a repeated phrase increases with each repetition, producing a positive feedback loop for most phrases tested.
rigor: empirical
provenance: published
source: "[[holtzman2020curious]]"
locator: "Figure 4; Section 4.3"
assumes: ["[[A pretrained transformer language model]]", "[[Next-token prediction on text]]", "[[Next-token prediction (definition)]]"]
unreported: [data, initialization, algorithm, regime]
about: ["[[Neural text degeneration]]"]
supports: ["[[Maximization-based decoding of a language model produces repetitive text]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In GPT-2, the probability that the model assigns to a phrase increases with each repetition of it, creating a positive feedback loop. The source reports this for the vast majority of phrases tested, regardless of phrase length and whether the phrases were sampled randomly or taken from human text (Figure 4). The paper's experiments use GPT-2 Large (Section 4.1).

```quote
Figure 4: The probability of a repeated phrase increases with each repetition, creating a positive feedback loop. We found this effect to hold for the vast majority of phrases we tested, regardless of phrase length or if the phrases were sampled randomly rather than taken from human text.
```

## Method

The source reports the measurement in Figure 4: it compares the model's probability of a repeated phrase as the repetition count grows, across phrase lengths, and for phrases sampled randomly and phrases taken from human text. The paper does not state in the figure caption which dataset or sampling procedure was used beyond those phrase sources.

## Remarks

The statement is about the model's next-token probability, not about a decoding algorithm: it describes a mechanism by which an already repeated phrase becomes more likely under the model.
