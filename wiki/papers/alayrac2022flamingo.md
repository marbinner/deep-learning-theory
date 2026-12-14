---
type: paper
title: "Flamingo: a Visual Language Model for Few-Shot Learning"
authors: ["Jean-Baptiste Alayrac", Jeff Donahue, Pauline Luc, Antoine Miech, Iain Barr, Yana Hasson, Karel Lenc, Arthur Mensch, Katie Millican, Malcolm Reynolds, Roman Ring, Eliza Rutherford, Serkan Cabi, Tengda Han, Zhitao Gong, Sina Samangooei, Marianne Monteiro, Jacob Menick, Sebastian Borgeaud, Andrew Brock, Aida Nematzadeh, Sahand Sharifzadeh, Mikolaj Binkowski, Ricardo Barreira, Oriol Vinyals, Andrew Zisserman, Karen Simonyan]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2204.14198"
summary: Introduces Flamingo, a family of visual language models that take text interleaved with images and videos as input and generate text, adapting to new visual tasks by few-shot in-context prompting without fine-tuning.
review: draft
---

## What it shows

- Flamingo is a family of visual language models that ingest a sequence of text tokens interleaved with images and/or videos and produce free-form text as output, adapting to new tasks by few-shot in-context prompting.
- The architecture bridges a frozen NFNet-F6 vision encoder, pretrained with a two-term contrastive objective, and a frozen Chinchilla language model, with two trainable components: a Perceiver Resampler that maps a variable number of visual features to a fixed number of 64 visual tokens, and gated cross-attention dense blocks interleaved between the frozen LM blocks, whose output is multiplied by a learnable $\tanh$ gate initialized to 0 so the model matches the pretrained LM at initialization.
- At a text token the model cross-attends only to the visual tokens of the last preceding image or video, which lets a model trained with at most 5 images per sequence use sequences of up to 32 shots at evaluation.
- The models are trained on a mixture of four web datasets (M3W, ALIGN, LTIP, VTP) by minimizing a weighted sum of per-dataset negative log-likelihoods of text given the visual inputs.
- A single Flamingo model, prompted with a few examples, sets a new state of the art in few-shot learning on a wide array of 16 multimodal language and image/video understanding tasks, and outperforms the fine-tuned state of the art on 6 of these 16 tasks despite using only 32 task-specific examples, around 1000 times less task-specific training data than the current state of the art.

## Limits

- The model card in the paper says the model "was developed for research purposes only" and should not be used in specific applications before proper risk analyses are conducted, and the paper's reproducibility checklist answers the question of releasing code, data and results with "[No] The code and the data are proprietary"; no weights are published.
- The paper trains on 500k steps but does not report the number of training tokens of the final models or their batch sizes, which "depend on the setting".
- Evaluation estimates on the five development benchmarks (COCO, OKVQA, VQAv2, MSVDQA, VATEX) may be biased by model selection, as the authors state.
