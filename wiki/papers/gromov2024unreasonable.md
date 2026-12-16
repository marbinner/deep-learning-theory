---
type: paper
title: "The Unreasonable Ineffectiveness of the Deeper Layers"
authors: [Andrey Gromov, Kushal Tirumala, Hassan Shapourian, Paolo Glorioso, Daniel A. Roberts]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2403.17887"
summary: Prunes blocks of deep transformer layers from open-weight language models, heals the mismatch with QLoRA fine-tuning, and reports little loss on question-answering benchmarks up to a model-dependent fraction of removed layers.
review: draft
---

## What it shows

- Defines layer pruning: choose a block of $n$ layers to remove by minimizing the angular distance between the inputs of layer $\ell$ and layer $\ell+n$, drop those layers, and optionally heal the mismatch at the next layer with parameter-efficient fine-tuning (Section 3.2).
- Prunes seven open-weight models from 2.7B to 70B parameters (Llama-2 7B/13B/70B, Qwen 7B/14B, Mistral-7B, Phi-2) with QLoRA healing on 164M or 328M tokens of C4, and evaluates MMLU and BoolQ (Section 4).
- Reports that MMLU and BoolQ accuracy stays close to the unpruned model until a model-dependent pruning fraction and then falls sharply to chance: around 45-55% for the Llama-2 family, 35% for Mistral-7B, 25% for Phi-2 and 20% for Qwen, with healing giving a modest improvement (Section 4.1, Figures 2 and 7).
- Reports that the angular distance between representations is smallest across deeper blocks, with the exception of blocks that include the final layer, and that a simpler strategy removing the deepest layers and healing performs comparably (Sections 4.3 and 4.4).
- Reports that without healing the C4 validation loss and QA accuracy both transition near the same pruning fraction, while after healing the C4 loss increases smoothly and slowly with the fraction removed (Section 4.2, Figure 3).
- Reports that GSM8K and HellaSwag degrade immediately with any amount of pruning on Llama-2 70B, while chain-of-thought MMLU retains a flat region like MMLU without chain of thought (Section 5, Figure 6).

## Limits

The paper is empirical: it states no theorem and does not establish why the deep layers can be removed. The measurements depend on the model family, on the choice of healing with QLoRA, and on the evaluation benchmark; question-answering accuracy is robust while next-token loss, GSM8K and HellaSwag are not, though chain-of-thought MMLU keeps a flat region like MMLU without chain of thought. The authors offer as hypotheses that the deeper layers are less important for storing knowledge and more important for higher-level computation, and say the cause remains open.
