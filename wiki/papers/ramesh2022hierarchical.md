---
type: paper
title: "Hierarchical Text-Conditional Image Generation with CLIP Latents"
authors: ["Aditya Ramesh", "Prafulla Dhariwal", "Alex Nichol", "Casey Chu", "Mark Chen"]
year: 2022
venue: "arXiv preprint"
arxiv: "2204.06125"
summary: "The DALL-E 2 paper: unCLIP generates an image from a caption by first generating a CLIP image embedding with a prior, then the image from that embedding with a diffusion decoder; on MS-COCO it reaches a zero-shot FID of 10.39."
review: draft
---

## What it shows

- The model generates an image from a caption by first generating a CLIP image embedding from the caption with a prior and then generating the image conditioned on the embedding with a diffusion decoder; the prior is either autoregressive over PCA-reduced quantized embeddings or a diffusion model over the continuous embedding (Abstract; Sections 2, 2.1, 2.2).
- The diffusion prior outperforms the autoregressive prior for comparable model size and reduced training compute in all of their comparisons (Sections 5.1, 5.2, 5.4, 5.5).
- unCLIP reaches a zero-shot FID of 10.39 on MS-COCO 256x256 with the diffusion prior, the best among the compared zero-shot models, and humans prefer it over GLIDE on diversity (70.5% ± 2.8%) while slightly preferring GLIDE on photorealism (48.9% ± 3.1%) (Sections 5.2, 5.4; Tables 1 and 2).
- The decoder, trained to invert the CLIP image encoder, produces variations of an image with DDIM at eta > 0, interpolations between images by slerping their embeddings, and text diffs by slerping between an image embedding and a normalized difference of text embeddings (Sections 3.1, 3.2, 3.3).
- Guiding the decoder with classifier-free guidance improves quality while the semantics stay fixed in the CLIP image embedding, and guidance hurts the FID of unCLIP much less than for GLIDE (Section 5.3); at the higher guidance scales used to generate photorealistic images, unCLIP yields greater diversity for comparable photorealism and caption similarity (Figure 10), though in the pairwise evaluations of Section 5.2, where each model's sampling hyperparameters were swept against a proxy for photorealism, humans slightly prefer GLIDE to unCLIP on caption similarity (45.3% ± 3.0% for the diffusion prior; Table 1), and GLIDE at guidance scale 2.0 is very close to unCLIP in photorealism and caption similarity while producing less diverse samples (Section 5.3).

## Limits

- unCLIP is worse at binding attributes to objects than a corresponding GLIDE model, struggles to render coherent text, and loses detail in complex scenes; the authors hypothesize that the first comes from the CLIP embedding not explicitly binding attributes to objects and the last from their decoder hierarchy producing an image at a base resolution of 64x64 and then upsampling it, and say it is possible that the CLIP embedding does not precisely encode the spelling of rendered text, an issue the BPE encoding they use makes worse by obscuring that spelling (Section 7).
- The paper's decoder, upsamplers and prior are trained only on the DALL-E dataset of approximately 250M images, and its CLIP encoder on the CLIP and DALL-E datasets together (approximately 650M images); the paper does not name the DALL-E dataset's contents. The production version is trained on a larger dataset (Appendix C).
- The paper trains a production version of unCLIP in addition to its own models: it uses similarly sized models with modified architectures, trained for longer on a larger dataset filtered for aesthetic quality and safety, and the paper reports hyperparameters for its paper models in Table 3 and gives none for the production version (Appendix C).
- The paper contains no statement about releasing weights or code, and its human evaluations rest on its own protocols and its own proxy model (Sections 5.2, Appendix A).