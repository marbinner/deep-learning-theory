---
type: result
summary: Under left-to-right tokenization on length-mismatch addition problems, GPT-3.5 always gets the fourth digit of the answer wrong and always gets the first three right, with the error magnitude only slightly biased toward off-by-one.
rigor: empirical
provenance: published
source: "[[singh2024tokenization]]"
locator: "Section 4.3, Figure 9"
models: []
architectures: ["[[Transformers]]"]
assumes: ["[[Few-shot decimal addition through a chat API]]", "[[Greedy decoding of few-shot addition responses through the chat API]]", "[[Numbers written with separators every three digits from the right]]", "[[Decimal addition task]]"]
unreported: [initialization, objective, regime]
review: draft
---

On the length-mismatch problems of the length-controlled set of [[decimal addition task|decimal addition]], posed to [[GPT-3.5 Turbo]] under left-to-right tokenization through the OpenAI chat API, the errors are extremely stereotyped: of the 91.25% of problems the model gets incorrect, it always gets the fourth digit of the answer wrong and always gets the first three digits right, which correspond to the first output token; the substitution in the fourth digit has only a slight preference for off-by-one, and the error magnitudes are fairly evenly distributed (Section 4.3, Figure 9 of [[singh2024tokenization]]). The pattern is not present under right-to-left tokenization. The paper reads the stereotyped pattern as highly suggestive of some underlying algorithm rather than fuzzy matching to similar problems in training, while stating that the mechanism for addition in these models remains unclear.

```quote
Specifically, in the length mismatch condition, the model always gets the fourth digit wrong. Furthermore, the model always gets the first 3 digits correct (corresponding to the first output token). In terms of how far off the model is on digit 4, Figure 9b shows that there’s a slight preference to off-by-one errors, but overall the specific substitution appears quite haphazard.
```

## Method

Empirical. [[singh2024tokenization]] analyze the wrong answers of [[GPT-3.5 Turbo]] on the length-mismatch problems of the length-controlled set (Appendix E.1), of which the model gets 91.25% incorrect (Figure 9), locating each error by digit position and by its magnitude, and report the distributions in Figure 9; Appendix D repeats the analysis on the model's top-5 log probabilities.

## Remarks

- The fourth digit is the first digit of the second output token under left-to-right tokenization of an 8-digit answer: the first output token covers the three most significant digits, which the model gets right, and the error falls at its boundary with the next token. The paper states the position of the error and its correspondence to the first output token; the account of the boundary is the wiki's reading of the paper's figures.
- The source reports no architecture, initialization or training objective: the model is a closed checkpoint evaluated through the API.
- The source's own account of the pattern is conditional: the paper calls the pattern "striking" and "highly suggestive of some underlying algorithm" while saying that "the mechanism for addition in LLMs remains unclear" (Section 4.3), and proposes the elucidation of the mechanism as work for interpretability researchers (Section 8).