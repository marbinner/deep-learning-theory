---
type: result
summary: "A function vector extracted from one in-context template still triggers its task on other prompt templates and in natural-text prompts in GPT-J."
rigor: empirical
provenance: published
source: "[[todd2024function]]"
locator: "Section 3.1, Table 3, and Appendix F"
assumes: ["[[Function vector]]", "[[In-context prompts for a task]]", "[[Next-token prediction on text]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Function vectors]]"]
review: draft
---

A [[Function vector|function vector]] extracted from ten-shot prompts in one template triggers its task when added at layer 9 of GPT-J to prompts written in other templates or as ordinary text. Across the six representative tasks and 20 additional in-context templates, adding the vector raises average accuracy from 32.3% to 76.2% on shuffled-label prompts and from 6.2% to 40.0% on zero-shot prompts. In natural-text templates that substitute a query word for "x", the antonym function vector raises the proportion of completions containing the correct antonym within five generated tokens from 0.0–2.7% without the vector to 46.0–67.7% with it (Table 3); the paper reports similarly elevated accuracy for capitalize, present-past, singular-plural, English-French and country-capital in Appendix F (Tables 12 and 15–18). The vector is added to the final token of the original prompt and to every subsequent token prediction during generation.

```quote
We evaluate FVs on GPT-J for these 20 templates in both shuffled-label and zero-shot settings. Across our 6 tasks, adding the FV executes the task with an average accuracy of $76.2\pm 13.8\%$ with shuffled labels and $40.0\pm 16.7\%$ in the zero-shot setting, while GPT-J only scores $32.3\pm 12.8\%$ and $6.2\pm 4.3\%$ on the same settings, respectively.
```

## Method

The function vectors are the ones extracted in Section 2.3 and evaluated at layer 9 of GPT-J (approximately one third of the depth). The 20 additional templates vary prefixes, delimiters and the form of the input-output pairs (Appendix C, Table 8). For natural-text prompts, the query word is substituted for a placeholder, the vector is added at the final token of the prompt and at every subsequent token prediction, the model generates five new tokens for the antonym, capitalize, present-past and singular-plural templates and ten for country-capital, and a regular expression checks whether the correct answer appears; results are averaged over five seeds (Appendix F, Tables 3 and 12–18). The paper also reports that natural-text examples of English-French and country-capital tasks sometimes translate or continue beyond the demonstrated word task (Table 4).

## Remarks

The paper reports the results as showing that the task representation transported during in-context learning is similar to one used in autoregressive prediction on natural text, and says this holds for all six tasks. The evaluation is on GPT-J, for the template results and for the remaining tasks' natural-text results in Appendix F; it does not establish that every function vector transfers to every context. As elsewhere in the paper, the test set is filtered to queries the model answers correctly in a ten-shot prompt. The paper does not report how the models were initialized; its Table 1 gives their sizes and training-token counts and cites earlier papers for their pretraining.
