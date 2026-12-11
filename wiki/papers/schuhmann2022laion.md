---
type: paper
title: "LAION-5B: An open large-scale dataset for training next generation image-text models"
authors:
  - Christoph Schuhmann
  - Romain Beaumont
  - Richard Vencu
  - Cade Gordon
  - Ross Wightman
  - Mehdi Cherti
  - Theo Coombes
  - Aarush Katta
  - Clayton Mullis
  - Mitchell Wortsman
  - Patrick Schramowski
  - Srivatsa Kundurthy
  - Katherine Crowson
  - Ludwig Schmidt
  - Robert Kaczmarczyk
  - Jenia Jitsev
year: 2022
venue: "36th Conference on Neural Information Processing Systems (NeurIPS 2022), Track on Datasets and Benchmarks"
arxiv: "2210.08402"
summary: "Introduces LAION-5B, an open dataset of 5.85 billion CLIP-filtered image-text pairs collected from Common Crawl, and shows that CLIP, GLIDE and Stable Diffusion models train on it."
review: draft
---

## What it shows

- LAION-5B, a dataset of 5.85 billion CLIP-filtered image-text pairs collected from Common Crawl, released openly: 2.32 billion English pairs, 2.26 billion from over 100 other languages, and 1.27 billion where a language could not be detected.
- Pairs were filtered by the cosine similarity between CLIP ViT-B/32 (multilingual CLIP for the non-English subsets) image and text embeddings, keeping those above 0.28 (English) or 0.26 (others), which removed about 90% of the original 50 billion candidates.
- CLIP models of the sizes of OpenAI's ViT-B/32, ViT-B/16 and ViT-L/14, trained with OpenCLIP on LAION-400M or LAION-2B-en, match the zero-shot classification and robustness performance of the original CLIP models on ImageNet and its distribution shifts.
- LAION-5B or its subsets trained CLIP reproductions, and were used to fine-tune GLIDE and to train Stable Diffusion, a public text-to-image model.

## Limits

- The alt-text of an image is not necessarily a description of it; it may be search-engine-optimization spam or a keyword list, so the text of a pair can be weakly informative.
- CLIP filtering carries the flaws and biases of the filtering model (ViT-B/32), leaving pairs with weak semantic connection in and accidentally removing some good ones.
- The dataset may overlap with downstream test sets included in Common Crawl, which could overstate the measured generalization.
- Automated safety filters (NSFW, watermark) are imperfect; 3% of images were tagged NSFW. The authors recommend research use only and advise against deployed systems without investigating model biases.
- After the release, LAION announced a temporary takedown of the datasets in December 2023 over reports of illegal content, to ensure they are safe before republishing them (https://laion.ai/notes/laion-maintenance/). As released, the dataset is no longer openly downloadable from the original repositories.
