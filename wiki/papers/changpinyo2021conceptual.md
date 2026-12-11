---
type: paper
title: "Conceptual 12M: Pushing Web-Scale Image-Text Pre-Training To Recognize Long-Tail Visual Concepts"
authors: [Soravit Changpinyo, Piyush Sharma, Nan Ding, Radu Soricut]
year: 2021
venue: "2021 IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR), pages 3557–3567"
arxiv: "2102.08981"
doi: 10.1109/CVPR46437.2021.00356
summary: "Builds Conceptual 12M, a dataset of 12.4 million image-text pairs collected by relaxing the filters of Conceptual Captions, and measures that pre-training on it beats Conceptual Captions on image captioning and retrieval."
review: draft
---

## What it shows

- Section 2.1: the construction of Conceptual Captions (CC3M) in four steps, image-based filtering, text-based filtering, image-and-text-based filtering and text transformation, of which the last replaces named entities by their hypernyms, deletes time-related spans and abstracts digits; the dataset consists of about 3.3M web images and their cleaned, hypernymized alt-texts.
- Table 1: the CC3M training set has 3,318,333 examples and captions of 10.3 ± 4.5 tokens, against 12,423,374 examples and 20.2 ± 16.3 tokens for CC12M.
- Section 2.2: CC12M relaxes the unimodal filters of CC3M, keeping the image-text filter: the maximum aspect ratio rises from 2 to 2.5, text of 3 to 256 words is allowed, candidates without prepositions are permitted, the word-repetition threshold is 0.2 and the rare-word count rises from 5 to 20; hypernymization is dropped except for replacing person names with the token `⟨PERSON⟩`, which transforms about 25% of the alt-texts.
- Section 2.3: on 100 examples rated by two annotators, 76.6% of CC12M captions score 4 or above on a 1–5 fit scale, against 90.3% reported for CC3M.
- Section 4.1 and Table 3: a captioning model pre-trained on CC12M and fine-tuned on COCO Captions reaches an overall CIDEr of 87.4 on the nocaps validation set, against 73.2 for the same model pre-trained on CC3M, and the two datasets together reach 90.2; without fine-tuning, CC3M is slightly better on most metrics.
- Section 4.1 and Table 7: fine-tuning the model pre-trained on CC12M on the CC3M training set gives a CIDEr of 105.4 on the CC3M development set, against 100.9 without pre-training, and evaluating the CC12M-pre-trained model on CC3M without fine-tuning gives 39.3.
- Section 4.2 and Table 8: CC12M outperforms CC3M in image retrieval on Flickr30K, with a recall at 1 of 58.5 against 52.3 after fine-tuning, and 42.5 against 35.4 without fine-tuning.

## Limits

- The comparison is between two datasets used to pre-train one architecture with two objectives: a Transformer encoder-decoder of 6 layers, hidden size 512 and 8 attention heads for image captioning, and the encoder alone with a contrastive loss for matching (Sections 3.1, 3.2 and 4.2). The paper does not test whether the ordering of the two datasets holds for other architectures or objectives.
- The evaluation of caption quality is a rough estimate on 100 examples rated by two annotators (Section 2.3), not the three-rater evaluation of Conceptual Captions.
- The two datasets differ in more than size: CC12M does not perform the hypernymization or the digit substitution of CC3M (Section 2.2), and the paper attributes the CIDEr of 39.3 that the CC12M-pre-trained model gets on CC3M without fine-tuning to the additional processing steps of CC3M (Section 4.1).
- The images of CC3M are excluded from CC12M in the experiments (Section 3).
