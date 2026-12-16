---
type: result
summary: On the length-controlled addition set, GPT-3.5's accuracy under left-to-right tokenization shows no trend with the number of carries in the sum, which the paper reads as showing the accuracy is not strongly affected by carries.
rigor: empirical
provenance: published
source: "[[singh2024tokenization]]"
locator: "Section 4.2, Figure 8"
models: []
architectures: ["[[Transformers]]"]
assumes: ["[[Few-shot decimal addition through a chat API]]", "[[Greedy decoding of few-shot addition responses through the chat API]]", "[[Decimal addition task]]"]
unreported: [initialization, objective, regime]
review: draft
---

On the length-controlled set of [[decimal addition task|decimal addition]] problems of Section 4.1 of [[singh2024tokenization]], the exact-match accuracy under left-to-right tokenization shows no positive or negative trend with the number of carries needed to solve the problem, on the length-match problems whose answer length matches at least one addend (the paper excludes the problems whose answer length does not match at least one addend, because the model misses 92% of those under left-to-right tokenization, Section 4.1), on subsets of problems that have at least 50 instances each. The paper reads the lack of a clear trend as indicating that the accuracy is not strongly affected by the number of carries, a human notion of difficulty.

```quote
A natural hypothesis given the above result may be that errors might just be correlated to some notion of difficulty, such as carries. In Figure 8, we find that this is generally not the case. Specifically, we consider the accuracy on subsets of problems based on how many carries are needed to solve them. [...] The lack of a clear positive or negative trend indicates that model performance is not strongly affected by the number of carries.
```

## Method

Empirical. [[singh2024tokenization]] group the length-controlled problems by the number of carries in their sum, keeping the groups with at least 50 problems, and report the accuracy of each group; for the left-to-right curve the paper excludes the problems whose answer length does not match at least one addend, because the model misses 92% of those (Section 4.1, Figure 8).

## Remarks

- The exclusion of the length-mismatch problems is part of the measurement as the source states it: under left-to-right tokenization the model misses most of those problems (92%), so the carry-count subsets of the left-to-right curve are built on the length-match problems only.
- The result is a statement about the absence of a trend on one model on one problem set; it does not say that carries never matter, and the source's own reading is that performance "is not strongly affected" by the number of carries.
- The source reports no architecture, initialization or training objective: the model is a closed checkpoint evaluated through the API.