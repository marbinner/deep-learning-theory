---
type: paper
title: "Conceptual Captions: A Cleaned, Hypernymed, Image Alt-text Dataset For Automatic Image Captioning"
authors: [Piyush Sharma, Nan Ding, Sebastian Goodman, Radu Soricut]
year: 2018
venue: "Proceedings of the 56th Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), pages 2556–2565, Melbourne, Australia"
doi: 10.18653/v1/P18-1238
aliases: ["Sharma 2018"]
summary: "Builds the Conceptual Captions dataset of about 3.3 million image-caption pairs by harvesting, filtering and hypernymizing alt-text from web pages, and compares captioning models trained on it with models trained on MS-COCO."
review: draft
---

## What it shows

- Section 1: Conceptual Captions is a dataset of about 3.3M image-description pairs, harvested from the alt-text attribute of images on the web and processed by an automatic pipeline that extracts, filters and transforms candidate pairs, where MS-COCO has 120,000 images with 5-way captions.
- Section 3: the pipeline runs over more than 5 billion images from about 1 billion English web pages. Image-based filtering keeps JPEGs whose dimensions both exceed 400 pixels and whose ratio of larger to smaller dimension is at most 2, and drops images that trigger pornography or profanity detectors, discarding more than 65% of candidates; text-based filtering keeps about 3% of the incoming candidates; filtering on image and text together discards about 60%; only 0.2% of the original candidate pairs pass.
- Section 3: named entities are matched against Google Knowledge Graph entries and replaced by their hypernyms, noun modifiers of certain types (proper nouns, numbers, units), dates, durations and preposition-based locations are removed, and about 20% of the samples are discarded during the transformation; keeping only concepts with a count over 100 leaves around 16,000 entity types.
- Section 4 and Table 3: the training set has 3,318,333 pairs, the validation set 28,355 and the test set 22,530; the training vocabulary is 51,201 unique tokens, and the captions of the training set average 10.3 tokens with a standard deviation of 4.5 and a median of 9.0.
- Table 2: on a random sample of 4K examples from the test split, over 90% of captions receive a majority of GOOD judgments from three raters.
- Section 5: a Transformer captioning model trained on Conceptual Captions is preferred by human raters on the Flickr 1K test set to the same model trained on MS-COCO, and the paper reports that models trained on Conceptual Captions hallucinate fewer objects, but the automatic metrics rank the COCO-trained models higher, which the paper reads as a failure of those metrics.

## Limits

- The paper evaluates captioning models, not image-text pretraining: the experiments use an Inception-ResNet-v2 image encoder and either an LSTM or a 6-layer Transformer decoder (Section 5.2), and it does not measure the dataset as a resource for contrastive pretraining.
- The captions are automatically transformed alt-text, not written for the images: the paper reports human judgments of their quality on a 4K sample and does not measure how often a caption misdescribes its image beyond that sample.
- The paper gives the dataset's GitHub repository address and says nothing about the licence of the images or of the captions, or about how the images are distributed.
- The paper gives the number of pairs as about 3.3M and the split counts exactly in Table 3; it does not state a single total for the three splits.
