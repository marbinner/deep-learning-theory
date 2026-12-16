---
type: result
summary: "A function vector for the cyclic antonym task triggers antonyms when added to a transformer, although no constant vector offset of word embeddings can implement a cyclic mapping."
rigor: empirical
provenance: published
source: "[[todd2024function]]"
locator: "Appendix A and Appendix L, Figure 29 and Table 22"
assumes: ["[[Function vector]]", "[[In-context prompts for a task]]", "[[Next-token prediction on text]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Function vectors]]"]
review: draft
---

Adding a [[Function vector|function vector]] for the antonym task to a transformer produces antonyms on zero-shot prompts, even though the antonym relation is cyclic and no single constant vector offset of word embeddings can represent it: if adding a constant offset $u$ to the embedding of a word produced the embedding of its antonym and adding $u$ again returned the original embedding, then $2u = 0$, so $u = 0$ and the two embeddings would be equal. The paper uses this as an argument that the action of a function vector is not a semantic vector offset. It reports that function vectors improve zero-shot accuracy on the antonym task in GPT-J (Table 6 and Figure 4) and on the next-item and previous-item tasks, whose data include cyclic subsets of days, months and letters, in GPT-J and all sizes of Llama 2 (Appendix L, Figure 29 and Table 22); the peak effect for those tasks is again in early-middle layers with a sharp drop about two thirds of the way through the network.

```quote
The first task analyzed in the paper is the antonym task. Because the antonym task is cyclic, it is a simple counterexample to the possibility that function vectors are just semantic vector offsets of language model word embeddings.
[...]
Since we are able to find a constant antonym function vector $v_{t}$ that, when added to the transformer, does cause cyclic behavior, we conclude that the action of $v_{t}$ is a new phenomenon. Function vectors act in a way different from simple semantic vector offsets.
```

> [!notation]
> - $u$ — a hypothetical constant offset added to a word embedding.

## Method

The function vector is extracted as in Section 2.3 and added at layers of the model in zero-shot prompts; accuracy is top-1 on the first answer token for the antonym task (Table 6) and for the next/previous-item tasks (Figure 29). The next-item dataset pairs words that are related by "next" (days, months, letters in cyclic order, numbers and roman numerals), and previous-item holds the reciprocal pairs; the models are GPT-J and Llama 2 7B, 13B and 70B, and the paper reports performance before and after adding the vector at each layer. Table 22 shows examples of cyclic boundary cases answered correctly with the next-item and previous-item vectors. The argument about constant offsets is in Appendix A.

## Remarks

The paper's argument concerns a hypothetical constant offset of word embeddings; Appendix A presents this argument alongside the vocabulary reconstruction and late-layer experiments as evidence that function vectors are not simple semantic vector offsets. The paper notes that the antonym and next/previous-item results are zero-shot accuracies on its test sets. It does not report how the models were initialized; its Table 1 gives their sizes and training-token counts and cites earlier papers for their pretraining.
