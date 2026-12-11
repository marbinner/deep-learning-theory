---
type: paper
title: "The Llama 4 herd: The beginning of a new era of natively multimodal AI innovation"
authors: [Meta]
year: 2025
venue: "Meta AI blog"
url: "https://ai.meta.com/blog/llama-4-multimodal-intelligence/"
aliases: ["Meta AI 2025 Llama 4 herd", "Llama 4 herd"]
summary: Meta's announcement of Llama 4 Scout and Llama 4 Maverick, describing their mixture-of-experts architecture, the iRoPE attention, their multimodal pre-training and their post-training pipeline.
review: draft
---

## What it shows

- Llama 4 Scout is a general purpose model with 17 billion active parameters, 16 experts and 109 billion total parameters, and a context of 10 million tokens (the section on post-training).
- Llama 4 is Meta's first mixture-of-experts model family; in the paragraph on Llama 4 Maverick the mixture-of-experts layers use a shared expert and routed experts, and Maverick interleaves dense and mixture-of-experts layers (the section on pre-training).
- Llama 4 is natively multimodal with early fusion: text and image tokens enter one model backbone, pre-training includes text, image and video data, and the vision encoder is based on MetaCLIP and was trained separately alongside a frozen Llama model (the section on pre-training).
- The iRoPE architecture interleaves attention layers that carry rotary position embeddings with attention layers that carry no positional embedding, and scales the attention temperature at inference time for length generalization (the section on post-training).
- Llama 4 pre-training uses FP8 precision and more than 30 trillion tokens of text, image and video data in 200 languages (the section on pre-training).
- Llama 4 is post-trained by lightweight supervised fine-tuning, then online reinforcement learning, then lightweight direct preference optimization, and Llama 4 Scout is pretrained and post-trained with a 256K context (the section on post-training).
- Llama 4 Scout was released on 5 April 2025 with open weights on Hugging Face and llama.com (the introduction).

## Limits

- This is a developer announcement, not a technical report: it does not give the depth, width, head counts, expert width or tokenizer size of either model, nor the optimizer, learning-rate schedule or batch size of pre-training.
- It states the shared expert in the paragraph that describes Llama 4 Maverick, and the 16 experts of Llama 4 Scout without saying how many of them are shared.
- It reports no parameter count to the last digit; the 109 billion total and 17 billion active parameters are rounded.
