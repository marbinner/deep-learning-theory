---
type: paper
title: "Learning Transferable Visual Models From Natural Language Supervision"
authors: [Alec Radford, Jong Wook Kim, Chris Hallacy, Aditya Ramesh, Gabriel Goh, Sandhini Agarwal, Girish Sastry, Amanda Askell, Pamela Mishkin, Jack Clark, Gretchen Krueger, Ilya Sutskever]
year: 2021
venue: "Proceedings of the 38th International Conference on Machine Learning (ICML 2021), PMLR 139:8748-8763"
arxiv: "2103.00020"
aliases: ["CLIP paper"]
summary: "The CLIP paper: image and text encoders trained from scratch by a contrastive objective on 400 million (image, text) pairs collected from the internet, and the zero-shot transfer of the resulting models to over 30 computer vision datasets."
review: draft
---

## What it shows

- CLIP is trained to predict which caption goes with which image among the $N \times N$ pairings of a batch of $N$ pairs, by a symmetric cross entropy loss over the cosine similarities of the image and text embeddings; the temperature of the softmax is a learnable parameter (Section 2.3).

> [!notation]
> - $N$ — the number of (image, text) pairs of one training batch.
- The models are trained from scratch on a new dataset of 400 million (image, text) pairs collected from the internet, called WIT, built by searching a list of 500,000 queries and class-balanced to at most 20,000 pairs per query, with a total word count similar to WebText (Sections 1 and 2.2, footnote 1).
- The image encoder is either a modified ResNet-50 or a Vision Transformer followed closely with one added layer normalization over the combined patch and position embeddings; the text encoder is a masked self-attention Transformer over a byte pair encoding (Section 2.4).
- Training uses Adam with decoupled weight decay, a cosine learning-rate schedule, a batch size of 32,768, mixed precision, 32 epochs, and a learnable temperature initialized to the equivalent of 0.07 and clipped so the logits scale by at most 100 (Section 2.5); Appendix F gives the hyperparameters, among them weight decay 0.2 and warm-up 2,000 iterations.
- The eight models span five ResNets and three Vision Transformers; the ViT-L/14 is trained for 32 epochs at 224 pixels and then for one more epoch at 336 pixels, and the model reported as "CLIP" throughout the paper is ViT-L/14@336px (Section 2.5, Table 20).
- The best CLIP model reaches 76.2% zero-shot top-1 accuracy on ImageNet, matching the original ResNet-50 without any of its 1.28 million labeled examples (Table 1, Section 3.1.3).
- Zero-shot CLIP models are more robust than supervised ImageNet models of similar accuracy under natural distribution shifts, and linear probing on CLIP features outperforms the best publicly available ImageNet model on 21 of 27 datasets (Sections 3.2 and 3.3).

## Limits

- The dataset is built from a query list taken from the English version of Wikipedia (Section 2.2, footnote 1), the text encoder uses a lower-cased byte pair encoding (Section 2.4), and the model card says the model has not been purposefully trained in or evaluated on any languages other than English.
- The zero-shot classifier is a multinomial logistic regression over L2-normalized embeddings with temperature scaling, so its performance depends on the class taxonomy chosen for each dataset (Sections 3.1.2 and 7).
- The paper's contamination analysis finds a median overlap of 2.2% with the evaluation datasets, with Country211 the largest at 21.5% (Section 5).
- The paper releases its code and pre-trained model weights (Section 1); the model card says the dataset itself will not be released.