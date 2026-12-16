---
type: definition
kind: object
family: dataset
summary: "A dataset of about 3.3 million image-caption pairs, harvested from the alt-text of images on the web and filtered and hypernymized by an automatic pipeline."
aliases: [CC3M, CC-3M]
axis: [data, target]
source: "[[Sharma 2018]]"
locator: "Sections 1, 3 and 6; Table 3"
modality: image
task: "a caption of an image: the alt-text of the image, filtered and with its named entities replaced by hypernyms"
examples: 3369218
classes:
input-size:
synthetic: no
review: draft
---

**Conceptual Captions** is a dataset of about 3.3 million image-caption pairs for training automatic image captioning, whose images and raw descriptions are harvested from the web: the description of a pair is the Alt-text HTML attribute of its image, and an automatic pipeline extracts, filters and transforms the candidate pairs, discarding most of them and replacing the named entities of a caption by their hypernyms, so that for example the names of two actors become the word *actors* ([[Sharma 2018]], Sections 1 and 3). The pipeline keeps JPEG images whose two dimensions both exceed 400 pixels and whose ratio of larger to smaller dimension is at most 2, discards images that trigger pornography or profanity detectors, discards text with no determiner, no noun or no preposition, and keeps only pairs in which a class label assigned to the image matches a token of its text; of more than 5 billion candidate images from about 1 billion English web pages, 0.2% of the pairs pass (Section 3). The training set holds 3,318,333 pairs, the validation set 28,355 and the test set 22,530, and the captions average 10.3 tokens in the training and validation sets and 10.1 in the test set (Table 3).

```quote
We present a new image captioning dataset, Conceptual Captions, which has several key characteristics: it has around 3.3M examples, an order of magnitude larger than the COCO image-captioning dataset; it consists of a wide variety of images, including natural images, product images, professional photos, cartoons, drawings, etc.; and, its captions are based on descriptions taken from original Alt-text attributes, automatically transformed to achieve a balance between cleanliness, informativeness, and learnability.
```

## Remarks

- The paper gives the size of the dataset as about 3.3M pairs and gives the three splits exactly in Table 3; it states no single total for them. The entry's `examples` is the sum of the three splits, 3,318,333 + 28,355 + 22,530 = 3,369,218.
- The examples are collected and not generated, so `synthetic` is `no`: the images and their alt-text come from web pages, and the pipeline only filters and rewrites the text. The rewriting is extensive: named entities are matched against Google Knowledge Graph entries and replaced by their hypernyms, noun modifiers of certain types (proper nouns, numbers, units), dates, durations and preposition-based locations are removed, and about 20% of the samples are discarded in the transformation; keeping only concepts with a count over 100 leaves around 16,000 entity types (Section 3).
- `classes` is empty: the task is to write a caption, not to assign one of a set of labels. `input-size` is empty: the paper filters images by dimension and does not say that it resizes them, so a pair has no fixed input size.
- The paper trains an RNN-based captioning model on non-hypernymized alt-text to show why the transformation is needed: the model reproduces names and places it cannot know from the image (Fig. 3). It evaluates the quality of the resulting captions on a random sample of 4K test examples, where over 90% of the captions receive a majority of GOOD judgments from three raters (Table 2).
- The paper reports that models trained on Conceptual Captions hallucinate fewer objects than models trained on MS-COCO and are preferred by human raters on the Flickr 1K test set (Fig. 5 and Table 4), while the automatic metrics rank the MS-COCO-trained models higher (Section 5.4.2). These are findings about the models it trained, not properties of the dataset.
- The construction is reviewed in [[changpinyo2021conceptual]], Section 2.1, which calls the dataset CC3M and gives the same figure of about 3.3M pairs, the same four steps of image-based, text-based and image-and-text-based filtering followed by text transformation, and the same example of two actors' names replaced by the word *actor*.
