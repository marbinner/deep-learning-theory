---
type: assumption
axis: architecture
summary: A transformer language model whose parameters are those of a standard pretrained checkpoint, decoder-only or encoder-only.
source: "[[sun2024transformer]]"
locator: "Section 2"
review: draft
---

A **pretrained transformer language model** is a transformer language model whose parameters are those of a standard pretrained checkpoint: a decoder-only model such as Llama2 or an encoder-only model such as BERT-Large. The condition fixes the architecture and the provenance of its weights; it does not say how the checkpoint was trained or what it is evaluated on.

```quote
Our experiments are primarily on two transformer models: Llama2 (Touvron et al. 2023), and on BERT-Large (Devlin et al. 2019). [...] We used the standard pretrained checkpoints for these models.
```

## Remarks

- The condition is the class of models the paper studies in its main experiments; its Appendix A.5 reports that Mistral-7B follows a similar trend, while Pythia-6.9B is less robust to modifications, especially to layer order.
- The condition says nothing about freezing: a result that evaluates the model without updating its parameters says so in its own text.
