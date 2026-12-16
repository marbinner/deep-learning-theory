---
type: result
summary: "Adding and subtracting function vectors of list tasks yields a vector that triggers the composed task on some tasks, outperforming the extracted vector and in-context learning there, while other tasks resist composition."
rigor: empirical
provenance: published
source: "[[todd2024function]]"
locator: "Section 3.3, Table 7, and Appendix K"
assumes: ["[[Function vector]]", "[[In-context prompts for a task]]", "[[Next-token prediction on text]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Function vectors]]"]
review: draft
---

For list tasks, the paper forms a composed vector by adding the function vectors of first-capital and last-copy and subtracting that of first-copy, and tests it as a function vector for the last-capital task. On GPT-J, the composed vector reaches 0.60 on last-country-capital against 0.15 for the extracted vector and 0.32 for ten-shot in-context learning, 0.95 on last-capitalize-first-letter against 0.76 and 0.75, 0.76 on last-capitalize against 0.64 and 0.91, and 0.41 on last-product-company against 0.30 and 0.35. Other tasks improve little or not at all: last-antonym is 0.07 against 0.02 for the extracted vector and 0.25 for in-context learning, last-English-French is 0.06 against 0.16 and 0.45, last-present-past is 0.29 against 0.18 and 0.89, and last-singular-plural is 0.29 against 0.28 and 0.90. The paper reports that some algebraic compositions outperform even in-context learning, and that other tasks resist composition. Results on Llama 2 13B and 70B show the same mixture of improvement and failure in Appendix K.

```quote
We find that some FVs can be composed, with algebraic compositions outperforming FVs and even ICL on some tasks. Other tasks, including some for which ICL and FVs perform well, resist vector composition.
```

## Method

The function vectors for the component list tasks are extracted as in Section 2.3. The composed vector is the sum of the First-Capital and Last-Copy vectors minus the First-Copy vector, or the analogous combination for each composed task (Eqs. 7 and 8). It is added at the usual intermediate layer to zero-shot prompts of the composed task. Unlike the other evaluations in the paper, this one includes all available samples of the task rather than only those answered correctly in ten-shot in-context learning, and it compares the composed vector with the vector extracted for the composed task and with ten-shot in-context learning (Table 7 and Appendix K). Accuracies are averaged over seeds.

## Remarks

The paper says the ability to compose may depend on separating "word-selection" from "word-transformation" as different components of a language task, and offers that as a hypothesis rather than a measured explanation. It does not report how the models were initialized; its Table 1 gives their sizes and training-token counts and cites earlier papers for their pretraining. The composition results are on the list-oriented tasks it constructs.
