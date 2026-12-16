---
type: result
summary: Prompted to repeat an L2R-tokenized addition problem in R2L tokenization before answering it, GPT-3.5 recovers nearly R2L-level accuracy, while answering in R2L tokenization alone does not recover it.
rigor: empirical
provenance: published
source: "[[singh2024tokenization]]"
locator: "Sections 5.1 and 5.2, Figures 10 and 11"
models: []
architectures: ["[[Transformers]]"]
assumes: ["[[Few-shot decimal addition through a chat API]]", "[[Greedy decoding of few-shot addition responses through the chat API]]", "[[Numbers written with separators every three digits from the right]]", "[[Decimal addition task]]"]
unreported: [initialization, objective, regime]
review: draft
---

On [[decimal addition task|decimal addition]] posed to [[GPT-3.5 Turbo]] through the OpenAI chat API, few-shot prompting the model to take a problem written in left-to-right tokenization, repeat it in right-to-left tokenization, and then answer it, recovers nearly the accuracy of receiving the problem in right-to-left tokenization in the first place; the accuracy grows with the number of shots as the model adheres more to the suggested repetition style (Section 5.1, Figure 10 of [[singh2024tokenization]]). The control of Section 5.2 removes the repetition: when the few-shot prompt only provides answers in right-to-left tokenization, incentivizing the model to answer in that direction without repeating the problem, answering in right-to-left tokenization alone does not improve performance to the degree that repeating in right-to-left tokenization does (Figure 11). The paper reads the two together as showing that the model can convert between tokenizations to solve problems correctly but does not do so implicitly in the forward pass, and that it is important for the model to see the problem in the preferred tokenization, not only to answer in it.

```quote
In Figure 10, we find that models indeed perform nearly as well at addition when converting L2R tokenization to R2L themselves as to when they receive the problem in R2L tokenization in the first place. Performance increases with the number of shots when converting L2R to R2L since the model adheres more to the (helpful) suggested repetition style. These results indicate that models can convert between tokenizations to solve problems correctly, but do not do so implicitly in the forward pass.
```

## Method

Empirical. [[singh2024tokenization]] few-shot prompt [[GPT-3.5 Turbo]] through the OpenAI chat API with problems in one tokenization direction, with and without asking the model to repeat the problem in the other direction before answering, and report the exact-match accuracy against the number of shots (Sections 5.1 and 5.2, Figures 10 and 11; example prompts in Appendix E.3).

## Remarks

- The two conditions of the control differ in what the model sees: in the repetition condition the problem itself is rewritten in the preferred tokenization, and in the answer-only condition only the answers are. The paper reads the difference as evidence that seeing the problem in the preferred tokenization matters.
- The paper cites the connection to chain-of-thought approaches (Nye et al. 2021; Kojima et al. 2022; Wei et al. 2022) as the inspiration for the experiment; the repetition is not itself a chain of thought over the arithmetic.
- The source reports no architecture, initialization or training objective: the model is a closed checkpoint evaluated through the API.
- In the reverse direction, giving a problem in right-to-left tokenization and prompting an answer in left-to-right tokenization, the model gets worse with more shots, because with fewer shots it ignores the prompt and answers in its preferred tokenization; adherence to the prompted format rises from 13.3% with 1 shot to 98.9% with 8 shots (Figure 11 caption).