---
type: assumption
axis: data
summary: "The training corpus is a web-scraped text collection in which the same token sequences occur many times, at counts from one to tens of thousands."
source: "[[kandpal2022deduplicating]]"
locator: "Section 2, Figure 3"
review: draft
---

The data are web-scraped text corpora — OpenWebText or C4 in the source — in which the same token sequences occur repeatedly: the corpora were deduplicated at the level of whole documents but still contain millions of sequences duplicated ten or more times, and some individual sequences duplicated tens of thousands of times. The condition says nothing about which sequences are duplicated or about the rest of the corpus; it fixes only that within-corpus duplication is large enough to measure its effect.

```quote
Both datasets contain millions of sequences that are duplicated 10 or more times, and some individual sequences are even duplicated tens of thousands of times.
```

## Remarks

- The source counts duplicates as exactly matching sequences, and says that near-duplicates and semantically similar duplicates are a harder notion it does not study (Section 6).
- The condition is weaker than "the corpus is deduplicated": the C4 copy [[kandpal2022deduplicating]] reuses has exact duplicates of at least 50 BPE tokens removed, and [[carlini2022quantifying]] also measures models trained on copies with near-duplicate documents removed and with 50-token strings removed, which memorize less (Section 5.2).
- A corpus of unique inputs does not meet this condition.