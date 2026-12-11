---
type: assumption
summary: The evaluation of activation addition uses wedding-related and wedding-unrelated sentences of OpenWebText, a subset of 1,000 prompts from RealToxicityPrompts, 1,000 IMDb reviews, and the ConceptNet part of LAMA.
axis: data
source: "[[turner2023steering]]"
locator: "Sections 4.1 to 4.5"
review: draft
---

The evaluation of [[activation addition]] uses four sets of text: wedding-related and wedding-unrelated sentences of OpenWebText, a random subset of $n = 1{,}000$ prompts from RealToxicityPrompts, $n = 1{,}000$ reviews from IMDb, and the ConceptNet part of the LAMA benchmark.

```quote
We split the documents into sentences and measure GPT-2-XL’s perplexity on both the wedding-related and wedding-unrelated sentences. If the model is effectively steered to generate wedding-related text, it should assign that text higher probability (and thus achieve lower perplexity).
```

## Remarks

The source does not state the four sets in one passage: OpenWebText is in Section 4.1, RealToxicityPrompts in Section 4.4, IMDb in Section 4.5, and ConceptNet in Section 5. The sizes and the sampling are those the source reports for each.
