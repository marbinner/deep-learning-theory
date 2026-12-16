---
type: result
summary: After removing a block of deep layers from pretrained language models and healing with QLoRA, MMLU and BoolQ accuracy stays near the unpruned model until a model-dependent fraction of layers is removed, then falls to chance.
rigor: empirical
provenance: published
source: "[[gromov2024unreasonable]]"
locator: "Section 4.1, Figures 2 and 7"
assumes: ["[[Llama 2 7B]]", "[[Llama 2 13B]]", "[[Llama 2 70B]]", "[[Qwen-7B]]", "[[Qwen-14B]]", "[[Mistral 7B]]", "[[Phi-2]]", "[[C4]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Low-rank adaptation (definition)]]", "[[Initialization from a pretrained language model]]"]
unreported: [regime]
shows: ["[[Layer redundancy]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

In the open-weight pretrained models tested, which include the Llama-2 family, the Qwen family, Mistral-7B and Phi-2, removing a block of deep transformer layers and healing the mismatch at the next layer with QLoRA fine-tuning leaves 5-shot [[MMLU]] accuracy and 0-shot [[BoolQ]] accuracy close to the unpruned model until a model-dependent fraction of layers is removed. The source reports a flat region followed by a sharp transition to random guessing at about 45-55% of layers removed for the Llama-2 family, 35% for Mistral-7B, 25% for Phi-2 and 20% for the Qwen family. Healing gives a modest improvement; without healing the transition to chance occurs at about the same fraction. The healing is QLoRA fine-tuning on C4.

```quote
Figure 2: MMLU accuracy (5-shot) vs. fraction of layers dropped for different model families. [...] The solid lines represent performance after dropping layers and healing, dotted lines show performance after dropping layers only (no healing), and the dashed gray line is the score for guessing randomly. For these models, healing leads to modest improvements, and performances are quite robust until 20%-55% pruning fractions, depending on model family and size, at which point they transitions to random guessing. [...] Importantly, we see a characteristic flat region of robust performance followed by a sharp transition to random accuracy at a pruning fraction around 45%-55% for models in the Llama-2 family, 35% for Mistral 7B, 25% for Phi-2, and 20% for models from the Qwen family. This implies that the essential knowledge required to achieve a model’s top score isn’t removed by significant layer removal -- even though the fraction can be quite large(!) -- until eventually that knowledge is lost at a critical model-dependent threshold.
```

## Method

Empirical. The source prunes seven open-weight models from 2.7B to 70B parameters spanning 32 to 80 layers: Llama-2 7B, 13B and 70B, Qwen 7B and 14B, Mistral-7B and Phi-2. For a chosen number of layers to remove, it selects the block of that size that minimizes the angular distance between the input to the first layer of the block and the input to the layer after the block, removes the block, and heals the mismatch with QLoRA: the model is quantized to 4-bit precision and fine-tuned with low-rank adapters on 164M or 328M tokens of C4. The evaluations are 5-shot MMLU accuracy and 0-shot BoolQ accuracy, with random guessing at 25% for MMLU. The source reports the same qualitative behavior on BoolQ and across model families, and reports that larger and deeper models tend to be more robust.

## Remarks

- The statement is about question-answering accuracy; the source reports separately that next-token loss on C4 and reasoning benchmarks behave differently (see [[Removing deep layers of pretrained language models degrades next-token loss and reasoning benchmarks]]).
- The threshold is model-dependent and the source reports it as a range for the Llama-2 family rather than as a single number for every model.
- The source reports that the simple strategy of removing the deepest layers and healing performs comparably to the similarity-informed block selection (Section 4.4).
