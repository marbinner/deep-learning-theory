---
type: definition
kind: procedure
summary: Decoding that samples each next token directly from the probabilities the language model predicts, without truncation or temperature scaling.
axis: algorithm
source: "[[holtzman2020curious]]"
locator: "Section 1 and Section 4.2"
review: draft
---

**Pure sampling from a language model** is the decoding procedure that draws each next token directly from the probability distribution the model predicts over its vocabulary, without truncating the support or rescaling by a temperature. The source contrasts it with nucleus sampling, which truncates the distribution, and with maximization-based decoding, which selects high-probability tokens rather than sampling ([[holtzman2020curious]], Sections 1 and 3).

```quote
Perhaps equally surprising is the right side of Figure 1, which shows that pure sampling — sampling directly from the probabilities predicted by the model — results in text that is incoherent and almost unrelated to the context. Why is text produced by pure sampling so degenerate? In this work we show that the “unreliable tail” is to blame. This unreliable tail is composed of tens of thousands of candidate tokens with relatively low probability that are over-represented in the aggregate.
```

## Remarks

The source reports that pure sampling has low repetition and lies closest to the human vocabulary distribution in its Zipf analysis, but produces incoherent text and has worse perplexity than human text (Sections 4.2, 5.1 and Table 1).
