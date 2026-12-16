---
type: result
summary: "In GPT-J, GPT-NeoX and Llama 2 70B, adding a function vector at an early-middle layer recovers the task demonstrated by ten-shot prompts on shuffled-label and zero-shot prompts."
rigor: empirical
provenance: published
source: "[[todd2024function]]"
locator: "Section 3.1, Table 2"
assumes: ["[[Function vector]]", "[[In-context prompts for a task]]", "[[Next-token prediction on text]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Function vectors]]"]
review: draft
---

In GPT-J 6B, GPT-NeoX 20B and Llama 2 70B, adding a [[Function vector|function vector]] at a layer near one third of the model's depth to a prompt that does not demonstrate the task makes the model perform the task. The vector is extracted from ten-shot prompts for one of six tasks—antonym, capitalize, country-capital, English-French, present-past and singular-plural—and added at the last token position of a shuffled-label ten-shot prompt or a zero-shot query. At layers 9, 15 and 26 respectively, the average accuracy over the six tasks on shuffled-label prompts rises from 39.1% to 90.8% in GPT-J, from 32.5% to 90.7% in GPT-NeoX and from 52.3% to 96.5% in Llama 2 70B; on zero-shot prompts it rises from 5.5% to 57.5%, from 6.7% to 57.1% and from 8.2% to 83.8%. On 34 additional tasks, GPT-J with the vector reaches 80.4% with shuffled labels and 46.1% zero-shot, and Llama 2 70B reaches 93.0% and 74.2%. The paper also reports that the function vector outperforms a layer average of hidden states (GPT-J, 79.5% against 90.8% with shuffled labels and 9.5% against 57.5% zero-shot).

```quote
Our first observation is that the base model is substantially unable to perform the tasks in the uninformative shuffled-label ICL and zero-shot settings; however, adding the FV allows the model to recover task performance significantly in both cases.
We also observe the proposed approach for constructing FVs via causal mediation outperforms the layer-averaging $\bar{\mathbf{h}}_{\ell}^{t}$ approach in both contexts.
```

## Method

The paper computes task-conditioned mean outputs of attention heads over 100 clean ten-shot prompts per task, ranks heads by average indirect effect over the tasks the model can perform in context, and forms the function vector as the sum of the selected heads' means (Section 2.3 and Appendix C). The evaluation adds the vector to the last token position at layer $|L|/3$ (layer 9 for GPT-J, 15 for GPT-NeoX, 26 for Llama 2 70B) and measures top-1 accuracy on the first token of the answer, averaged over six tasks and five random seeds. Test queries are filtered to those the model answers correctly given a ten-shot in-context prompt; the paper reports that including incorrect in-context answers gives similar results (Appendix D). The shuffled-label prompts replace each demonstration's label with a random one, and the zero-shot prompts contain only the query. The 34 additional tasks are listed in Appendix E.

## Remarks

The paper reports that the same pattern holds for all three sizes of Llama 2 (7B, 13B and 70B, Appendix J) and for abstractive and extractive task sets. It does not report how the models were initialized; its Table 1 gives their sizes and training-token counts and cites earlier papers for their pretraining. The result is an observation on the models and tasks measured, not a claim that every task or model has a recoverable function vector; the paper notes tasks among the additional 34, such as lowercase first letter, person-sport, synonym and sentiment, on which the vector has little effect (Figure 12).
