---
type: result
summary: Nearly all remaining addition misses of GPT-3.5 under either tokenization direction are off-by-one, and nearly all of them occur in the last digit of an output token, across token boundaries rather than within a three-digit token.
rigor: empirical
provenance: published
source: "[[singh2024tokenization]]"
locator: "Section 4.4"
models: []
architectures: ["[[Transformers]]"]
assumes: ["[[Few-shot decimal addition through a chat API]]", "[[Greedy decoding of few-shot addition responses through the chat API]]", "[[Numbers written with separators every three digits from the right]]", "[[Decimal addition task]]"]
unreported: [initialization, objective, regime]
review: draft
---

On the length-controlled set of [[decimal addition task|decimal addition]], after the length-mismatch problems of the previous result are set aside, the remaining misses of [[GPT-3.5 Turbo]] under either tokenization direction are almost all off-by-one: of the 25 problems missed under right-to-left tokenization, 24 are off-by-one, and of the 56 missed under left-to-right tokenization on length-match problems, 53 are; and for nearly all of these — all 24 in the right-to-left case and 51 of the 53 in the left-to-right case — the error occurs in the last digit of an output token, regardless of the tokenization direction (Section 4.4 of [[singh2024tokenization]]). The paper reads this as evidence that off-by-one errors are more likely across token boundaries than in the middle of a three-digit token. The paper then connects the observation to length generalization as its own hypothesis, with preliminary evidence: using 3-digit tokens may make length generalization easier, because a model then crosses a token boundary every third digit rather than every digit.

```quote
For R2L tokenization, of the 25 problems missed, 24 are due to off-by-one (either above or below) errors. For L2R tokenization, of the 56 problems missed, 53 are due to off-by-one (either above or below) errors. For nearly all these off-by-one errors [...] regardless of tokenization direction, we find that the error itself occurs in the last digit of an output token. This result suggests that off-by-one errors are more likely across token boundaries as opposed to in the middle of a 3-digit token.
```

## Method

Empirical. [[singh2024tokenization]] take the problems the model misses after the length-mismatch condition is accounted for — 25 of 1300 under right-to-left tokenization and 56 of 900 under left-to-right tokenization on length-match problems (Appendix E.1) — and classify each error by its magnitude and by its position within the output token (Section 4.4).

## Remarks

- The claim is about where the error falls in the output, not about the arithmetic: the last digit of a three-digit token is its least significant digit, and the paper's reading is that a boundary between tokens is a place where the model's computation is more error-prone.
- The connection to length generalization is the paper's hypothesis, stated with "preliminary evidence"; the paper does not test it on longer numbers.
- The source reports no architecture, initialization or training objective: the model is a closed checkpoint evaluated through the API.