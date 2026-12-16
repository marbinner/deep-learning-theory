---
type: assumption
summary: Five natural-language classification datasets from Min et al. (2022), with randomly assigned demonstration labels and larger numbers of demonstrations evaluated in models with long context windows.
axis: [data, target]
source: "[[lin2024dual]]"
locator: "Section 6.3 and Appendix F"
review: draft
---

The task is natural-language classification on five datasets used by [[min2022rethinking]]: `glue-mrpc`, `glue-rte`, `tweet_eval-hate`, `sick` and `poem-sentiment`. The demonstrations are generated with the code of [[min2022rethinking]], so each demonstration input is paired with a random label instead of its gold label, while the evaluation input keeps its true label. The number of in-context demonstrations is increased beyond the few-shot range of [[min2022rethinking]] up to the context capacity of each evaluated model.

```quote
The classification task adopts five datasets including (i) glue-mrpc (Dolan & Brockett, 2005), (ii) glue-rte (Dagan et al., 2005), (iii) tweet_eval-hate (Barbieri et al., 2020),
(iv) sick (Marelli et al., 2014), and (v) poem-sentiment (Sheng & Uthus, 2020).
[...]
https://github.com/Alrope123/rethinking-demonstrations released by Min et al. (2022) to generate the same data and evaluate LLMs with a larger context length capacity aiming at a larger number of in-context examples.
We selected Mistral 7B (32768), Mixtral 8$\times$7B (32768), Llama2 13B (4096), Llama2 70B (4096), and GPT-4 (8192) for our experiments, with the integers in parentheses indicating the maximum context length for each model.
```

## Remarks

- The condition fixes the data and the target treatment; a statement that assumes it names the models and the number of examples it reports.
- The paper extends the random-label experiments of [[min2022rethinking]] because those use at most 32 demonstrations and could not show how performance behaves at larger numbers.
