---
type: paper
title: "DataComp: In search of the next generation of multimodal datasets"
authors: [Samir Yitzhak Gadre, Gabriel Ilharco, Alex Fang, Jonathan Hayase, Georgios Smyrnis, Thao Nguyen, Ryan Marten, Mitchell Wortsman, Dhruba Ghosh, Jieyu Zhang, Eyal Orgad, Rahim Entezari, Giannis Daras, Sarah Pratt, Vivek Ramanujan, Yonatan Bitton, Kalyani Marathe, Stephen Mussmann, Richard Vencu, Mehdi Cherti, Ranjay Krishna, Pang Wei Koh, Olga Saukh, Alexander Ratner, Shuran Song, Hannaneh Hajishirzi, Ali Farhadi, Romain Beaumont, Sewoong Oh, Alex Dimakis, Jenia Jitsev, Yair Carmon, Vaishaal Shankar, Ludwig Schmidt]
year: 2023
venue: "NeurIPS 2023 Datasets and Benchmarks Track"
arxiv: "2304.14108"
summary: "A benchmark of dataset design for image-text pretraining: a candidate pool of 12.8B image-text pairs from Common Crawl, two tracks, four compute scales, standardized CLIP training and 38 evaluation tasks."
review: draft
---

## What it shows

- DataComp is a testbed for dataset experiments in which the training code and the compute budget are held fixed and participants propose training sets, either by filtering a fixed candidate pool (the filtering track) or by bringing their own data that does not overlap with the evaluation testbed (the BYOD track).
- The candidate pool, CommonPool, is 12.8B image-text pairs collected from Common Crawl and released as an index of image URL-text pairs under a CC-BY-4.0 license, with NSFW filtering, deduplication against the evaluation sets and face blurring applied in its construction.
- The benchmark has four compute scales, small, medium, large and xlarge, which increase the pool and the number of samples seen by a factor of ten at each step, from 12.8M to 12.8B samples, and train a ViT-B/32, ViT-B/32, ViT-B/16 and ViT-L/14 respectively with a contrastive CLIP objective.
- The baseline experiments find that smaller, more stringently filtered datasets can generalize better than the unfiltered pool: at the 12.8B scale the best filtering baseline raises ImageNet zero-shot accuracy by 6.9 percentage points over the unfiltered pool, and the best baseline, DataComp-1B (1.4B samples), trains a CLIP ViT-L/14 from scratch to 79.2% zero-shot ImageNet accuracy, 3.7 points above OpenAI's CLIP ViT-L/14 at the same training procedure and compute.

## Limits

- The paper reports its baselines as experiments at the four scales it defines; it does not prove that the ranking of filtering methods transfers to other training recipes, and it checks this only by substituting the image encoder and by ablating hyperparameters (Section 5.2 and Appendix L).
- DataComp evaluates zero-shot classification and retrieval on 38 tasks; the paper notes that ImageNet accuracy is highly correlated with the average over them but that the correlation with individual datasets varies, sometimes negatively (Section 5.3).
- The pool is an index of URLs, not the images themselves, so the data is not self-contained and the paper cannot guarantee that the linked resources persist (Appendix S, Q14).
