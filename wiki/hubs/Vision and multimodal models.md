---
type: hub
summary: "Released models that see, hear or draw, open-weight and closed: image encoders, vision-language models, segmenters, image generators and speech models, each with its architecture and training."
symbol: '\mathbb{R}^{H \times W \times 3}'
---

Each entry below is a catalogue entry for one released model whose input or output is not only text: its size, its encoder and decoder, the components it is built from, its pretraining data and objective, each part linked to the entry of the component it uses. The numbers of an open-weight model are read from its published configuration file and its paper. A closed model has only what its developer disclosed, and the rest stays empty. The language models are in [[Language models]], and the [[Network components|components]] these models are built from have hubs of their own.

## Image classification and representation

- [[ResNet-50]] (trained-model) — Microsoft Research's 50-layer residual network for ImageNet classification of 2015, on Hugging Face as microsoft/resnet-50.
- [[EfficientNet-B7]] (trained-model) — Google's largest EfficientNet of 2019, scaled in depth, width and resolution together, on Hugging Face as google/efficientnet-b7.
- [[ViT-B-16]] (trained-model) — Google's base vision transformer with 16-pixel patches, pretrained on ImageNet-21k and fine-tuned on ImageNet, on Hugging Face as google/vit-base-patch16-224.
- [[ViT-H-14]] (trained-model) — Google's huge vision transformer with 14-pixel patches, pretrained on ImageNet-21k, on Hugging Face as google/vit-huge-patch14-224-in21k.
- [[Swin-L]] (trained-model) — Microsoft's large Swin Transformer, with attention in shifted local windows, on Hugging Face as microsoft/swin-large-patch4-window7-224.
- [[ConvNeXt-L]] (trained-model) — Meta's large ConvNeXt of 2022, a convolutional network redesigned after the vision transformer, on Hugging Face as facebook/convnext-large-224.
- [[BEiT-L]] (trained-model) — Microsoft's large BEiT, pretrained by predicting the tokens of masked image patches, on Hugging Face as microsoft/beit-large-patch16-224.
- [[MAE ViT-H]] (trained-model) — Meta's huge vision transformer pretrained as a masked autoencoder, on Hugging Face as facebook/vit-mae-huge.
- [[DINO ViT-B-16]] (trained-model) — Meta's base vision transformer trained by self-distillation without labels, on Hugging Face as facebook/dino-vitb16.
- [[DINOv2 ViT-g]] (trained-model) — Meta's giant DINOv2 of 2023, self-supervised on a curated collection of images, on Hugging Face as facebook/dinov2-giant.

## Vision and language

- [[CLIP ViT-L-14]] (trained-model) — OpenAI's contrastive image-text model of 2021 with a large vision transformer, on Hugging Face as openai/clip-vit-large-patch14.
- [[OpenCLIP ViT-bigG-14]] (trained-model) — LAION's open reproduction of CLIP at its largest size, trained on LAION-2B, on Hugging Face as laion/CLIP-ViT-bigG-14-laion2B-39B-b160k.
- [[SigLIP So400m]] (trained-model) — Google's image-text model trained with a sigmoid loss on pairs in place of the softmax contrastive loss, on Hugging Face as google/siglip-so400m-patch14-384.
- [[BLIP-2]] (trained-model) — Salesforce's model that connects a frozen image encoder to a frozen language model through a querying transformer, on Hugging Face as Salesforce/blip2-opt-2.7b.
- [[LLaVA-1.5 13B]] (trained-model) — the visual instruction-tuned model of Liu and colleagues, a CLIP image encoder joined to a language model by a learned projection, on Hugging Face as liuhaotian/llava-v1.5-13b.
- [[Idefics2 8B]] (trained-model) — Hugging Face's open vision-language model of 2024, on Hugging Face as HuggingFaceM4/idefics2-8b.
- [[PaliGemma 3B]] (trained-model) — Google's vision-language model of a SigLIP image encoder and a Gemma decoder, on Hugging Face as google/paligemma-3b-pt-224.
- [[InternVL2.5 78B]] (trained-model) — Shanghai AI Laboratory's open vision-language model, on Hugging Face as OpenGVLab/InternVL2_5-78B.
- [[Florence-2 Large]] (trained-model) — Microsoft's sequence-to-sequence vision model that captions, detects and segments from a text prompt, on Hugging Face as microsoft/Florence-2-large.

## Detection and segmentation

- [[OWLv2]] (trained-model) — Google's open-vocabulary object detector built on an image-text backbone, on Hugging Face as google/owlv2-base-patch16-ensemble.
- [[Segment Anything ViT-H]] (trained-model) — Meta's promptable segmentation model of 2023, trained on the SA-1B masks, on Hugging Face as facebook/sam-vit-huge.
- [[SAM 2 Hiera-L]] (trained-model) — Meta's successor to Segment Anything, which segments in images and in videos, on Hugging Face as facebook/sam2-hiera-large.

## Image generation

- [[DiT-XL-2]] (trained-model) — the diffusion transformer of Peebles and Xie, class-conditional on ImageNet at 256 pixels, on Hugging Face as facebook/DiT-XL-2-256.
- [[Stable Diffusion 1.5]] (trained-model) — the latent diffusion text-to-image model of 2022, on Hugging Face as stable-diffusion-v1-5/stable-diffusion-v1-5.
- [[Stable Diffusion XL]] (trained-model) — Stability AI's larger latent diffusion model of 2023, on Hugging Face as stabilityai/stable-diffusion-xl-base-1.0.
- [[Stable Diffusion 3 Medium]] (trained-model) — Stability AI's rectified-flow model with a multimodal diffusion transformer, on Hugging Face as stabilityai/stable-diffusion-3-medium.
- [[FLUX.1 dev]] (trained-model) — Black Forest Labs' rectified-flow transformer for text-to-image generation, on Hugging Face as black-forest-labs/FLUX.1-dev.

## Speech

- [[Whisper large-v3]] (trained-model) — OpenAI's encoder-decoder speech recognition model trained on weakly supervised audio, on Hugging Face as openai/whisper-large-v3.
- [[wav2vec 2.0 Large]] (trained-model) — Meta's self-supervised speech model, fine-tuned on 960 hours of LibriSpeech, on Hugging Face as facebook/wav2vec2-large-960h.

## Closed models

- [[DALL-E 2]] (trained-model) — OpenAI's text-to-image model of 2022 that generates an image from a CLIP image embedding; its weights are not released.
- [[Imagen]] (trained-model) — Google's text-to-image diffusion model of 2022 conditioned on a frozen T5 text encoder; its weights are not released.
- [[Flamingo]] (trained-model) — DeepMind's visual language model of 2022 for few-shot learning from interleaved images and text; its weights are not released.
- [[Sora]] (trained-model) — OpenAI's video generation model of 2024, which its technical report describes as a diffusion transformer on patches of space and time; its weights are not released.
