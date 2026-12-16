---
type: result
summary: On length-controlled 7- to 9-digit addition posed to gpt-3.5-turbo-0301, left-to-right tokenization matches right-to-left when the answer's digit length equals an addend's, and drops to 8.25% when the answer is longer than both addends.
rigor: empirical
provenance: published
source: "[[singh2024tokenization]]"
locator: "Section 4.1, Figure 7"
models: []
architectures: ["[[Transformers]]"]
assumes: ["[[Few-shot decimal addition through a chat API]]", "[[Greedy decoding of few-shot addition responses through the chat API]]", "[[Numbers written with separators every three digits from the right]]", "[[Decimal addition task]]"]
unreported: [initialization, objective, regime]
review: draft
---

On [[decimal addition task|decimal addition]] with operands of 7 to 9 digits, posed as few-shot problems through the OpenAI chat API to the gpt-3.5-turbo-0301 checkpoint of [[GPT-3.5 Turbo]] and scored on a length-controlled set of 1300 problems — 100 problems for each triplet of digit lengths in which the addends and the answer have 7 to 9 digits — the accuracy under left-to-right tokenization is similar to that under comma-enforced right-to-left tokenization when the answer's digit length equals that of one of the addends (the length match condition), and drops to 8.25% when the answer is longer than both addends (the length mismatch condition), the case the paper's problem set contains (Section 4.1, Figure 7 of [[singh2024tokenization]]). The paper suspects the drop is due to the misalignment between the tokenization of the input and of the output rather than to a carry-related notion of difficulty, and explores error patterns in the next three subsections without testing that account; the paper says the mechanism for addition in these models remains unclear.

```quote
As shown in Figure 7, we find that L2R tokenization has similar performance to R2L tokenization when the answer’s length in digits is the same as one of the inputs (which we refer to as the “length match” condition). When the answer is longer than the inputs (due to a final carry), L2R tokenization is significantly worse, with accuracy dropping down to 8.25% – we refer to this as the “length mismatch” condition. We suspect that this strong effect may be due to the misalignment between input and output tokenizations (as illustrated in Figure 1) rather than some carry-related notion of problem difficulty, which we explore in the next few subsections.
```

## Method

Empirical. [[singh2024tokenization]] generate 100 random problems for each of the 13 triplet digit-length combinations in which the addends and the answer have 7 to 9 digits (Appendix E.1), pose them to the gpt-3.5-turbo-0301 checkpoint under both tokenization conditions as in Section 2.1, and report the exact-match accuracy separated by whether the answer length matches one of the addend lengths (Section 4.1, Figure 7).

## Remarks

- The length mismatch condition is the one in which the answer of a sum is longer than its addends, which happens when the addition carries into a new digit; under left-to-right tokenization the token boundaries of the answer then fall at different digit positions than those of the operands, which is the alignment the paper suspects.
- The paper states the mechanism as a suspicion, not a finding: the misalignment account is what the error analysis that follows explores, and the paper says the mechanism for addition in these models "remains unclear" (Section 4.3).
- The source reports no architecture, initialization or training objective: the model is a closed checkpoint evaluated through the API. The wiki's records of [[GPT-3.5 Turbo]] and [[GPT-4]] give no architecture beyond a transformer-style language model.