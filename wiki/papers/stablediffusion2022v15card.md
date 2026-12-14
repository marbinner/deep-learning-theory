---
type: paper
title: "Stable Diffusion v1-5 model card"
authors: [Robin Rombach, Patrick Esser]
year: 2022
venue: "Hugging Face model card"
url: https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-v1-5
aliases: ["SD 1.5 model card", "stable-diffusion-v1-5 model card", "Stable Diffusion v1-5 model card"]
summary: "The model card of the Stable Diffusion v1-5 checkpoint: a latent text-to-image diffusion model fine-tuned from v1-2 for 595k steps at 512x512 on laion-aesthetics v2 5+, with its licence, training procedure and optimizer."
review: draft
---

## What it shows

- Describes Stable Diffusion as a latent text-to-image diffusion model capable of generating photo-realistic images given any text input, a Latent Diffusion Model that uses a fixed, pretrained CLIP ViT-L/14 text encoder as suggested in the Imagen paper (Model Card; Model Details).
- States that the Stable-Diffusion-v1-5 checkpoint was initialized with the weights of the Stable-Diffusion-v1-2 checkpoint and subsequently fine-tuned on 595k steps at resolution 512x512 on "laion-aesthetics v2 5+" and 10% dropping of the text-conditioning to improve classifier-free guidance sampling (Model Card).
- Gives the training data as LAION-2B (en) and subsets thereof (Training).
- Lists the six checkpoints of the family and their training: v1-1 at 237k steps at 256x256 on laion2B-en then 194k steps at 512x512 on laion-high-resolution; v1-2 resumed from v1-1, 515k steps at 512x512 on "laion-improved-aesthetics" (a subset of laion2B-en filtered to images with an original size >= 512x512, estimated aesthetics score > 5.0 and estimated watermark probability < 0.5); v1-3 resumed from v1-2, 195k steps on "laion-improved-aesthetics"; v1-4 resumed from v1-2, 225k steps on "laion-aesthetics v2 5+"; v1-5 resumed from v1-2, 595k steps at 512x512 on "laion-aesthetics v2 5+"; stable-diffusion-inpainting resumed from v1-5 with 5 additional input channels and 440k steps (Training).
- Describes the training procedure: images are encoded through an autoencoder with a relative downsampling factor of 8 mapping images of shape H x W x 3 to latents of shape H/f x W/f x 4; text prompts are encoded through a ViT-L/14 text-encoder; the non-pooled output of the text encoder is fed into the UNet backbone via cross-attention; the loss is a reconstruction objective between the noise that was added to the latent and the prediction made by the UNet (Training).
- Gives the training hardware, optimizer, gradient accumulation, batch size and learning-rate schedule: 32 x 8 x A100 GPUs, AdamW, gradient accumulation 2, batch 32 x 8 x 2 x 4 = 2048, and a learning rate warmed up to 0.0001 for 10,000 steps and then kept constant (Training).
- Names the licence as the CreativeML OpenRAIL M license and gives the developer, the model type and the language (Model Details).
- Lists the limitations: the model does not achieve perfect photorealism, cannot render legible text, performs poorly on compositional tasks, was trained mainly with English captions, its autoencoding part is lossy, it was trained on LAION-5B which contains adult material, and no deduplication was used so some memorization of duplicated training images is observed (Limitations).
- Estimates the emissions of the Stable Diffusion v1 training: A100 PCIe 40GB, 150000 hours, AWS US-east, 11250 kg CO2 eq (Environmental Impact).
- Evaluates the checkpoints with different classifier-free guidance scales and 50 PNDM/PLMS sampling steps, and evaluates them on 10000 random prompts from the COCO2017 validation set at 512x512 resolution with 50 PLMS steps (Evaluation Results).

## Limits

- The card gives no parameter count, no architecture numbers (no layer count, widths, head counts) and no configuration file of its own; the numbers of the architecture are read from the configuration files of the released repository, which the card's repository holds.
- The card describes the Stable Diffusion v1 family; the v1-5-specific facts are the 595k-step fine-tune of the checkpoint section and the checkpoint list.
- It is a model card, not a peer-reviewed report; the paper that introduces the model class is [[rombach2022high]].
- The repository this card belongs to is a mirror of the now deprecated `runwayml/stable-diffusion-v1-5`; the card says the mirror is not affiliated with RunwayML, and the card's own text is based on the DALL-E Mini model card with modifications marked.
- The card gives no release date of the v1-5 checkpoint; the repository's own history is not part of the card.
