---
type: assumption
summary: The model is a transformer pretrained with the causal language-modeling objective on a corpus of natural text, and is not trained on the task family it is later prompted with.
axis: objective
source: "[[shen2023]]"
locator: "Section 3.1"
review: draft
---

The model is trained with the causal language-modeling objective on sequences of natural text, and the pretraining corpus does not exclusively and explicitly contain sequences pertinent to the family of tasks the model is later prompted with: the model is never trained on the in-context learning objective on a restricted family of tasks. This is the setup of [[In-context learning|in-context learning]] in large language models, as opposed to the setup of models trained from scratch on prompts from one function class.

```quote
The widely-known ability of ICL emerges in pre-trained models ($\mathcal{M}$) that are obtained by training on CLM objective with natural language text as described in section 2.1. Sequences in the pretraining corpus of natural language have a complicated relationship with the family of tasks $\mathcal{F}$ that they can perform using ICL. [...] However, we know that the pretraining corpus does not exclusively and explicitly contain sequences pertinent to $\mathcal{F}$. We refer to this training of Transformers with “natural” data (not necessarily natural language), which does not explicitly train it to perform ICL, as training with the CLM objective.
```

## Remarks

- The assumption names the objective and the data of pretraining together, because the source states them together: the point is that neither the objective nor the corpus is the in-context learning objective on a restricted task family.
- [[shen2023]] use this assumption to separate two claims: that in-context learning of pretrained models is equivalent to gradient descent, and that some choice of transformer weights simulates gradient descent on a task. The constructions and experiments of the gradient-descent accounts train models with the in-context learning objective and so establish the second claim, not the first (their Section 3.1).
