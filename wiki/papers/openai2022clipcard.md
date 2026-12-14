---
type: paper
title: "Model Card: CLIP"
authors: [OpenAI]
year: 2022
venue: "OpenAI CLIP repository"
url: "https://github.com/openai/CLIP/blob/main/model-card.md"
aliases: ["CLIP model card"]
summary: "The model card of the CLIP release: the staged release dates of the model variants, the encoders and the contrastive objective, the crawling and YFCC100M sources of the training data, and the intended use and limitations."
review: draft
---

## What it shows

- The CLIP model was developed by researchers at OpenAI, uses a masked self-attention Transformer as a text encoder and an image encoder trained to maximize the similarity of (image, text) pairs via a contrastive loss, with a variant in which the image encoder is a Vision Transformer (Model Type).
- The staged release named the variants and their dates: one model equivalent to ViT-B/32 and the RN50 first, then RN101, RN50x4, then in July 2021 the RN50x16 and ViT-B/16, and in January 2022 the RN50x64 and ViT-L/14, and the ViT-L/14@336px in April 2022 (Model Versions).
- The training data is publicly available image-caption data, gathered by crawling a handful of websites and using commonly-used pre-existing image datasets such as YFCC100M, with a large portion from the crawling of the internet; the dataset itself is not released (Data; Data Mission Statement).
- The model is intended as a research output for AI researchers, any deployed use is out of scope, and the model has not been trained in or evaluated on languages other than English (Intended Use; Out-of-Scope Use Cases).
- The card reports the model's limitations: it struggles with fine-grained classification and counting, poses fairness and bias issues that depend on class design, and its evaluation with linear probes can underestimate performance (Limitations; Bias and Fairness).

## Limits

- The card names no licence for the weights, gives no parameter count, and describes the base model family rather than one variant; the architecture numbers of each variant are read from the paper and the configuration of the released weights.
- It states no optimizer, learning-rate schedule, batch size or training precision, and no token count for the training data.
- The card in the repository is written for the CLIP models as a family and its Model Type section describes the base ResNet50 model; the Hugging Face copy of the card for `openai/clip-vit-large-patch14` gives the ViT-L/14 as the image encoder of that release.