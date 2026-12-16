---
type: result
summary: The tokenization effect on few-shot addition persists in later GPT-3.5 versions, is mitigated but not removed in GPT-4, and returns in GPT-4 Turbo; the digit-length mismatch still drives the left-to-right drop.
rigor: empirical
provenance: published
source: "[[singh2024tokenization]]"
locator: "Section 6, Figures 12 and 13"
models: []
architectures: ["[[Transformers]]"]
assumes: ["[[Few-shot decimal addition through a chat API]]", "[[Greedy decoding of few-shot addition responses through the chat API]]", "[[Numbers written with separators every three digits from the right]]", "[[Decimal addition task]]"]
unreported: [initialization, objective, regime]
review: draft
---

On the same [[decimal addition task|decimal addition]] problems, the tokenization-dependent effect measured in Section 3 of [[singh2024tokenization]] persists across five held-out OpenAI model checkpoints: later versions of [[GPT-3.5 Turbo]] exhibit as strong an effect from the tokenization direction; the effect is mitigated slightly in [[GPT-4]]'s March version and mitigated strongly in its most recent version; and in the most recent [[GPT-4 Turbo]] model the effect becomes stronger again (Section 6, Figure 12). On the length-controlled problems of Section 4.1, the digit-length mismatch between the answer and the addends is again the main reason for the performance drop under left-to-right tokenization in the four checkpoints on which that analysis could be run — gpt-4-0314 had been removed from the API — and the effect is weaker in [[GPT-4]] than in [[GPT-3.5 Turbo]] and stronger in [[GPT-4 Turbo]] than in [[GPT-4]] (Figure 13). The paper hypothesizes that the increased scale of training [[GPT-4]] lets it better override the tokenization-induced inductive bias, and reads the resurgence in the smaller [[GPT-4 Turbo]] as supporting this hypothesis.

```quote
Later versions of GPT-3.5 exhibit as strong an effect due to tokenization direction. The effect is mitigated slightly in GPT-4’s March version, and mitigated strongly in GPT-4’s most recent version. [...] Interestingly, in the most recent GPT-4 Turbo model, the effect of tokenization becomes stronger again.
```

## Method

Empirical. [[singh2024tokenization]] evaluate the five held-out checkpoints — gpt-3.5-turbo-0613, gpt-3.5-turbo-1106, gpt-4-0314, gpt-4-0613 and gpt-4-1106-preview — on the same addition problems as the main experiment (Figure 12), and report the length-controlled analysis (Figure 13) on the checkpoints on which it could be run: gpt-4-0314 had been removed from the API by the time of this analysis (footnote 14).

## Remarks

- The checkpoints are evaluated as released through the API; the paper knows nothing of what the updates between versions entail, and says so: "without knowing what these updates entail, however, it's hard to draw conclusions as to why this may be the case" (Section 6).
- The scale account is the paper's hypothesis, not a measurement: the models' sizes and training data are not public, and the paper says it does not know whether [[GPT-4 Turbo]] is smaller than [[GPT-4]] ("We assume this is a smaller, maybe distilled, version of GPT-4", footnote 11).
- The experiments on gpt-4-0314 for the length-controlled analysis could not be run, because the model was removed from the API (footnote 14).
- The source reports no architecture, initialization or training objective for any of the checkpoints.