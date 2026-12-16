---
type: result
summary: Comma-enforced right-to-left digit tokenization largely improves few-shot decimal addition accuracy in GPT-3.5 and GPT-4 over the tokenizer's native left-to-right segmentation, with the gap up to 20 percent.
rigor: empirical
provenance: published
source: "[[singh2024tokenization]]"
locator: "Section 3.1, Figure 4"
models: []
architectures: ["[[Transformers]]"]
assumes: ["[[Few-shot decimal addition through a chat API]]", "[[Greedy decoding of few-shot addition responses through the chat API]]", "[[Numbers written with separators every three digits from the right]]", "[[Decimal addition task]]"]
unreported: [initialization, objective, regime]
review: draft
---

On [[decimal addition task|decimal addition]] with operands of 7 to 9 digits, posed as few-shot problems through the OpenAI chat API to [[GPT-3.5 Turbo]] and [[GPT-4]], comma-enforced right-to-left tokenization of the digits largely improves accuracy over the tokenizer's native left-to-right segmentation: as the number of shots grows from 1 to 8, the accuracy of the right-to-left condition rises from 95.6% at 1 shot to 97.8% at 8 shots, and of the left-to-right condition from 68.5% at 1 shot to 75.6% at 8 shots (Section 3.1, Figure 4 of [[singh2024tokenization]]; the 8-shot result is also in Figure 1). The paper reports the gap as up to 20% in favour of right-to-left tokenization, reads it as an inductive bias of the tokenization, and controls for two confounds: the model is largely agnostic to which single-token separator is used (space, dot, dollar sign, hash), so the effect is not the comma itself (Section 3.2, Figure 5), and neither separator-enforced left-to-right tokenization nor extra spaces around the operators recovers the right-to-left performance (Section 3.3, Figure 6).

```quote
When using commas to separate digits and enforce R2L tokenization, we observed greatly improved average performance (8-shot result in Figure 1). We found that increasing the number of shots (Figure 4) led to a larger increase for the L2R tokenization (from 68.5% 1-shot to 75.6% 8-shot) than for the R2L tokenization (from 95.6% 1-shot to 97.8% 8-shot) indicating that in-context learning may slightly mitigate the (harmful) bias of L2R tokenization.
```

## Method

Empirical. [[singh2024tokenization]] pose few-shot decimal addition of 7- to 9-digit operands to GPT-3.5 and GPT-4 through the OpenAI Chat Completions API, with the digits segmented left-to-right by the tokenizer (its native behaviour, chunks of up to 3 digits) or right-to-left by commas every three digits from the right, and report the exact-match accuracy of the extracted answers (Sections 2 and 3).

## Remarks

- The two conditions differ in where the token boundaries fall between the digits of the operands and of the answer, not in the arithmetic: the same problems are posed both ways. The direction of the segmentation is what varies; the paper's controls check the comma as a data-pattern confound and the extra tokens as a compute confound.
- The right-to-left condition is enforced through the prompt, because the chat API accepts input text only, not input tokens (Section 2.2). The tokenizer of the models studied is not varied; the paper studies the segmentation the tokenizer applies to the given text.
- The source reports no architecture, initialization or training objective for the models it evaluates: they are closed models accessed through the API. The wiki's records of [[GPT-3.5 Turbo]] and [[GPT-4]] give no architecture beyond a transformer-style language model for GPT-4.
- The paper states the mechanism behind the improvement as open: it reads the stereotyped error patterns of Section 4 as "highly suggestive of some underlying algorithm" while saying that "the mechanism for addition in LLMs remains unclear" (Section 4.3), and it proposes as the "gold experiment" for tokenization effects training the same architecture on the same data under different number tokenizations, which it calls intractable in academic settings (Section 8).