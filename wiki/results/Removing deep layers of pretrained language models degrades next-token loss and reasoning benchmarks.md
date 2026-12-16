---
type: result
summary: Removing deep layers from pretrained language models increases C4 next-token loss smoothly after healing and degrades GSM8K and HellaSwag with any pruning, even while question-answering accuracy stays robust.
rigor: empirical
provenance: published
source: "[[gromov2024unreasonable]]"
locator: "Section 4.2, Figure 3; Section 5, Figure 6"
assumes: ["[[Llama 2 7B]]", "[[Llama 2 13B]]", "[[Llama 2 70B]]", "[[Qwen-7B]]", "[[Qwen-14B]]", "[[Mistral 7B]]", "[[Phi-2]]", "[[C4]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Low-rank adaptation (definition)]]", "[[Initialization from a pretrained language model]]"]
unreported: [regime]
shows: ["[[Layer redundancy]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Removing deep layers from pretrained language models has effects that question-answering accuracy does not show. After QLoRA healing, the normalized C4 validation loss of the seven models rises slowly and roughly linearly with the fraction of layers removed, continuing smoothly through the pruning fractions where MMLU and BoolQ accuracy falls sharply to chance. On Llama-2 70B, GSM8K and HellaSwag degrade immediately with any amount of pruning, while chain-of-thought MMLU retains a flat region of robust performance like MMLU without chain of thought. Without healing, the C4 validation loss transitions to random guessing at approximately the same pruning fraction as the question-answering benchmarks.

```quote
Without healing, we see that there is a somewhat sharp(ish) transition to random guessing for each model at approximately the pruning fraction that the QA benchmark accuracies also sharply transition to random guessing, suggesting that models are hopelessly harmed at this point, cf. Figure 2. [...] Next, contrasting the scales of both plots, we see that healing significantly restores the next-token prediction ability of all the models to near-unpruned levels, with the loss increasing slowly and linearly with layer dropping. [...] Most strikingly -- from a scientific perspective -- is the post-healing continuity through the pruning fractions where we previously found sharp transitions for the QA benchmarks: this decoupling illustrates one way of disconnecting (or creating a miscalibration) between performance on downstream tasks -- such as MMLU and BoolQ -- and continuous measures of performance -- such as the cross-entropy loss. [...] on the one hand, both GSM8K and HellaSwag, our two reasoning tasks, exhibit immediate degradation in performance with any amount of pruning, correlating with a similar decrease in the perplexity evals (Figure 3); on the other hand, CoT-MMLU shows a relatively flat region of robust performance with pruning, analogous to our previous results on QA benchmarks (e.g. Figure 2).
```

## Method

Empirical. The models and pruning and healing procedure are those of [[Removing deep layers of pretrained language models leaves question answering robust up to a model-dependent fraction]]: Llama-2 7B, 13B and 70B, Qwen 7B and 14B, Mistral-7B and Phi-2, pruned by the similarity-informed block selection and healed with QLoRA on 164M or 328M tokens of C4. The C4 validation loss is normalized by $\log V$ where $V$ is the vocabulary size, so that random guessing has loss one. The reasoning evaluations on Llama-2 70B are GSM8K, HellaSwag and chain-of-thought MMLU. The source reports the loss and reasoning results in Figures 3 and 6.

> [!notation]
> - $V$ — the vocabulary size of the model.

## Remarks

- The loss is normalized by the log of the vocabulary size, as the source states; the statement refers to this normalized C4 validation loss.
- The reasoning evaluations are on Llama-2 70B, whereas the C4 loss is reported for all seven models.
